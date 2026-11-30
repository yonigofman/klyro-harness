use super::{Backend, Client, Error, account, string, timed};
use klyro_agent::ModelInfo;
use serde_json::{Value, json};
use std::collections::HashSet;

impl Backend {
    /// Discover display names, invocation IDs and reasoning choices for the signed-in account.
    pub async fn models(&self) -> Result<Vec<ModelInfo>, Error> {
        timed(25, self.load_models()).await
    }

    async fn load_models(&self) -> Result<Vec<ModelInfo>, Error> {
        let mut client = Client::open(self).await?;
        if !account(&mut client).await? {
            return Err(Error::SignIn);
        }
        let mut models = Vec::new();
        let mut ids = HashSet::new();
        let mut cursors = HashSet::new();
        let mut cursor = None;
        loop {
            let page = client.call("model/list", json!({
                "cursor": cursor, "limit": 50, "includeHidden": false, "modelProvider": "openai"
            })).await?;
            for entry in page["data"].as_array().ok_or(Error::Protocol)? {
                if entry["hidden"] == true
                    || entry["inputModalities"]
                        .as_array()
                        .is_some_and(|modalities| !modalities.iter().any(|m| m == "text"))
                {
                    continue;
                }
                let id = string(entry, "id")?;
                if ids.insert(id.to_owned()) {
                    models.push(catalog_model(id, entry)?);
                }
                if models.len() > 256 {
                    return Err(Error::Limit);
                }
            }
            match page.get("nextCursor") {
                None | Some(Value::Null) => return Ok(models),
                Some(Value::String(next)) if cursors.len() < 16 && cursors.insert(next.clone()) => {
                    cursor = Some(next.clone());
                }
                _ => return Err(Error::Protocol),
            }
        }
    }
}

fn catalog_model(id: &str, entry: &Value) -> Result<ModelInfo, Error> {
    let efforts = entry["supportedReasoningEfforts"]
        .as_array()
        .ok_or(Error::Protocol)?
        .iter()
        .map(|e| string(e, "reasoningEffort").map(str::to_owned))
        .collect::<Result<Vec<_>, _>>()?;
    let default_effort = entry["defaultReasoningEffort"]
        .as_str()
        .and_then(|default| efforts.iter().find(|e| *e == default))
        .cloned();
    Ok(ModelInfo {
        id: id.to_owned(),
        model: string(entry, "model")?.to_owned(),
        display_name: string(entry, "displayName")?.to_owned(),
        efforts,
        default_effort,
        is_default: entry["isDefault"] == true,
        context_window: None,
    })
}
