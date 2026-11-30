//! Explicit CLI-only transport. The endpoint, model and sample are fixed so a
//! workspace prompt, user-supplied URL or environment proxy cannot enter this request.
use bytes::Bytes;
use http_body_util::{BodyExt, Full, Limited};
use hyper::{
    Request,
    client::conn::http1,
    header::{CONTENT_TYPE, HOST},
};
use hyper_util::rt::TokioIo;
use klyro_agent::{Failure, Observation, Provider, ReadInput, Step, TokenUsage, async_trait};
use serde::Deserialize;
use serde_json::json;
use tokio::{
    io::{AsyncRead, AsyncWrite},
    net::TcpStream,
    task::JoinSet,
};

const ADDRESS: &str = "127.0.0.1:11434";
const MODEL: &str = "gemma3:1b";
const RESPONSE_LIMIT: usize = 32 * 1024;

#[derive(Default)]
pub(super) struct LocalProvider {
    answered: bool,
    usage: Option<TokenUsage>,
}

#[derive(Deserialize)]
struct Response {
    done: bool,
    prompt_eval_count: Option<u64>,
    eval_count: Option<u64>,
    message: Message,
}
#[derive(Deserialize)]
struct Message {
    role: String,
    content: String,
}

fn request_body(question: &str, fixture: &str) -> Bytes {
    json!({
        "model": MODEL, "stream": false, "options": {"num_predict": 256},
        "messages": [
            {"role":"system","content":"Explain this synthetic workload using only the supplied observation."},
            {"role":"user","content":format!("{question}\n\nRecorded observation:\n{fixture}")}
        ]
    }).to_string().into()
}

async fn answer(
    stream: impl AsyncRead + AsyncWrite + Unpin + Send + 'static,
    body: Bytes,
) -> Result<(String, Option<TokenUsage>), Failure> {
    let (mut sender, connection) = http1::handshake(TokioIo::new(stream))
        .await
        .map_err(|_| Failure::Provider)?;
    // Dropping the run also aborts the HTTP connection driver.
    let mut driver = JoinSet::new();
    driver.spawn(connection);
    let req = Request::post("/api/chat")
        .header(HOST, ADDRESS)
        .header(CONTENT_TYPE, "application/json")
        .body(Full::new(body))
        .map_err(|_| Failure::Provider)?;
    let response = sender
        .send_request(req)
        .await
        .map_err(|_| Failure::Provider)?;
    if !response.status().is_success() {
        return Err(Failure::Provider);
    }
    let bytes = Limited::new(response.into_body(), RESPONSE_LIMIT)
        .collect()
        .await
        .map_err(|_| Failure::Provider)?
        .to_bytes();
    let res: Response = serde_json::from_slice(&bytes).map_err(|_| Failure::Provider)?;
    if !res.done || res.message.role != "assistant" || res.message.content.trim().is_empty() {
        return Err(Failure::Provider);
    }
    let usage = res
        .prompt_eval_count
        .zip(res.eval_count)
        .map(|(input, output)| TokenUsage { input, output });
    Ok((res.message.content, usage))
}

#[async_trait]
impl Provider for LocalProvider {
    async fn next(
        &mut self,
        question: &str,
        observation: Option<&Observation>,
    ) -> Result<Step, Failure> {
        if let Some(counts) = self.usage.take() {
            return Ok(Step::Usage(counts));
        }
        if self.answered {
            return Ok(Step::Finish);
        }
        match observation {
            None => Ok(Step::Read {
                name: "fixture.read".into(),
                input: ReadInput::SelectedFixture,
            }),
            Some(Observation::Denied) => Err(Failure::Tool),
            Some(Observation::Read(reading)) => {
                let stream = TcpStream::connect(ADDRESS)
                    .await
                    .map_err(|_| Failure::Provider)?;
                let (text, usage) = answer(stream, request_body(question, &reading.0)).await?;
                self.usage = usage;
                self.answered = true;
                Ok(Step::Paragraph(text))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    /// Exercise the production HTTP client and parser without opening a port or running a model.
    async fn exchange(
        status: u16,
        response: &[u8],
    ) -> Result<(String, Option<TokenUsage>), Failure> {
        let (client, mut server) = tokio::io::duplex(128 * 1024);
        let body = request_body(crate::QUESTION, crate::FIXTURE);
        let expected = body.clone();
        let wire = format!(
            "HTTP/1.1 {status} test\r\nContent-Length: {}\r\n\r\n",
            response.len()
        );
        let reply = [wire.as_bytes(), response].concat();
        let peer = tokio::spawn(async move {
            let mut headers = Vec::new();
            while !headers.ends_with(b"\r\n\r\n") {
                headers.push(server.read_u8().await.unwrap());
                assert!(headers.len() < 8192);
            }
            let headers = String::from_utf8(headers).unwrap().to_ascii_lowercase();
            assert!(headers.starts_with("post /api/chat http/1.1\r\n"));
            assert!(!headers.contains("authorization"));
            let mut received = vec![0; expected.len()];
            server.read_exact(&mut received).await.unwrap();
            let payload: serde_json::Value = serde_json::from_slice(&received).unwrap();
            assert_eq!(payload["model"], MODEL);
            assert_eq!(payload["stream"], false);
            assert!(
                payload["messages"][1]["content"]
                    .as_str()
                    .unwrap()
                    .contains(crate::FIXTURE)
            );
            assert!(payload.get("tools").is_none());
            server.write_all(&reply).await.unwrap();
        });
        let result = answer(client, body).await;
        peer.await.unwrap();
        result
    }

    #[test]
    fn local_http_contract_and_safe_errors() {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(async {
            let valid = br#"{"done":true,"prompt_eval_count":24,"eval_count":5,"message":{"role":"assistant","content":"Synthetic readiness finding."}}"#;
            assert_eq!(exchange(200, valid).await.unwrap(), ("Synthetic readiness finding.".into(), Some(TokenUsage {input:24, output:5})));
            let oversized = vec![b'x'; RESPONSE_LIMIT + 1];
            let cases: &[(u16, &[u8])] = &[
                (401, b"Bearer hidden-test-value"),
                (200, b"invalid json"),
                (200, br#"{"done":false,"message":{"role":"assistant","content":"partial"}}"#),
                (302, b"redirect"),
                (200, &oversized),
            ];
            for &(status, body) in cases {
                assert_eq!(exchange(status, body).await, Err(Failure::Provider));
            }
        });
    }
}
