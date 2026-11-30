//! A private JSONL connection to one Codex child. Dropping it kills and reaps the child.
use super::{Backend, Error};
use async_process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use futures::io::{AsyncBufRead, AsyncBufReadExt, AsyncWriteExt, BufReader};
use serde_json::{Value, json};
use std::{collections::VecDeque, env};
use tempfile::TempDir;

const FRAME_LIMIT: usize = 256 * 1024;

pub(super) struct Client {
    _child: Child,
    directory: TempDir,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    next_id: u32,
    pending: VecDeque<Value>,
    bytes_left: usize,
    frames_left: usize,
    allow_dynamic_calls: bool,
}

impl Client {
    pub async fn open(backend: &Backend) -> Result<Self, Error> {
        let backend = backend.clone();
        let mut client = blocking::unblock(move || Self::spawn(&backend)).await?;
        client.call("initialize", json!({
            "clientInfo": {"name": "klyro", "title": "Klyro", "version": env!("CARGO_PKG_VERSION")},
            "capabilities": {"experimentalApi": true}
        })).await?;
        client.write(json!({"method":"initialized"})).await?;
        Ok(client)
    }

    fn spawn(backend: &Backend) -> Result<Self, Error> {
        let directory = tempfile::tempdir().map_err(|_| Error::Unavailable)?;
        std::fs::create_dir_all(&backend.home).map_err(|_| Error::Unavailable)?;
        let mut cmd = Command::new(backend.executable());
        cmd.current_dir(directory.path()).env_clear();
        for key in [
            "PATH",
            "HOME",
            "USER",
            "TMPDIR",
            "SystemRoot",
            "LOCALAPPDATA",
            "APPDATA",
            "USERPROFILE",
            "LANG",
            "HTTPS_PROXY",
            "HTTP_PROXY",
            "NO_PROXY",
            "SSL_CERT_FILE",
        ] {
            if let Some(val) = env::var_os(key) {
                cmd.env(key, val);
            }
        }
        cmd.env("CODEX_HOME", &backend.home)
            .args(["app-server", "--listen", "stdio://"]);
        // Codex owns its credentials. No editor configuration, workspace, MCP tools,
        // developer shell or stored conversation is needed to answer a text prompt.
        for setting in [
            "cli_auth_credentials_store='auto'",
            "forced_login_method='chatgpt'",
            "model_provider='openai'",
            "default_permissions='klyro'",
            "permissions.klyro.filesystem={ ':root' = 'deny' }",
            "permissions.klyro.network.enabled=false",
            "approval_policy='never'",
            "web_search='disabled'",
            "project_doc_max_bytes=0",
            "skills.include_instructions=false",
            "mcp_servers={}",
            "history.persistence='none'",
            "shell_environment_policy.inherit='none'",
            "features.shell_tool=false",
            "features.unified_exec=false",
            "features.apps=false",
            "features.plugins=false",
            "features.hooks=false",
            "features.multi_agent=false",
            "features.multi_agent_v2=false",
            "features.code_mode=false",
            "features.computer_use=false",
            "features.image_generation=false",
            "features.skip_host_skill_discovery=true",
        ] {
            cmd.args(["-c", setting]);
        }
        let mut child = cmd
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true)
            .reap_on_drop(true)
            .spawn()
            .map_err(|e| {
                if e.kind() == std::io::ErrorKind::NotFound {
                    Error::Missing
                } else {
                    Error::Unavailable
                }
            })?;
        Ok(Self {
            input: child.stdin.take().ok_or(Error::Unavailable)?,
            output: BufReader::new(child.stdout.take().ok_or(Error::Unavailable)?),
            _child: child,
            directory,
            next_id: 0,
            pending: VecDeque::new(),
            bytes_left: 4 * 1024 * 1024,
            frames_left: 4096,
            allow_dynamic_calls: false,
        })
    }

    pub fn cwd(&self) -> &std::path::Path {
        self.directory.path()
    }

    pub fn allow_dynamic_calls(&mut self) {
        self.allow_dynamic_calls = true;
    }

    pub async fn reply_to_tool(
        &mut self,
        id: Value,
        success: bool,
        text: &str,
    ) -> Result<(), Error> {
        self.write(json!({"id": id, "result": {
            "success": success, "contentItems": [{"type": "inputText", "text": text}]
        }}))
        .await
    }

    async fn write(&mut self, msg: Value) -> Result<(), Error> {
        let mut bytes = serde_json::to_vec(&msg).map_err(|_| Error::Protocol)?;
        bytes.push(b'\n');
        self.input
            .write_all(&bytes)
            .await
            .map_err(|_| Error::Protocol)?;
        self.input.flush().await.map_err(|_| Error::Protocol)
    }

    pub async fn call(&mut self, method: &str, params: Value) -> Result<Value, Error> {
        self.next_id += 1;
        let id = self.next_id;
        self.write(json!({"id":id,"method":method,"params":params}))
            .await?;
        loop {
            let msg = self.read().await?;
            if msg.get("method").is_none() && msg["id"].as_u64() == Some(u64::from(id)) {
                if msg.get("error").is_some() {
                    return Err(Error::Protocol);
                }
                return msg.get("result").cloned().ok_or(Error::Protocol);
            }
            // Notifications can race their corresponding RPC response.
            if matches!(method, "turn/start" | "account/login/start") && msg.get("method").is_some()
            {
                self.pending.push_back(msg);
            }
        }
    }

    pub async fn notification(&mut self) -> Result<Value, Error> {
        if let Some(msg) = self.pending.pop_front() {
            return Ok(msg);
        }
        self.read().await
    }

    async fn read(&mut self) -> Result<Value, Error> {
        self.frames_left = self.frames_left.checked_sub(1).ok_or(Error::Limit)?;
        let bytes = read_line(&mut self.output, self.bytes_left.min(FRAME_LIMIT)).await?;
        self.bytes_left -= bytes.len();
        let msg: Value = serde_json::from_slice(&bytes).map_err(|_| Error::Protocol)?;
        if !msg.is_object() {
            return Err(Error::Protocol);
        }
        if msg.get("method").is_some()
            && msg.get("id").is_some()
            && !(self.allow_dynamic_calls && msg["method"] == "item/tool/call")
        {
            return Err(Error::Protocol);
        }
        Ok(msg)
    }
}

async fn read_line(
    input: &mut (impl AsyncBufRead + Unpin),
    limit: usize,
) -> Result<Vec<u8>, Error> {
    let mut line = Vec::new();
    loop {
        let chunk = input.fill_buf().await.map_err(|_| Error::Protocol)?;
        if chunk.is_empty() {
            return Err(Error::Protocol);
        }
        let end = chunk.iter().position(|b| *b == b'\n').map(|i| i + 1);
        let n = end.unwrap_or(chunk.len());
        if n > limit - line.len() {
            return Err(Error::Limit);
        }
        line.extend_from_slice(&chunk[..n]);
        input.consume_unpin(n);
        if end.is_some() {
            return Ok(line);
        }
    }
}
