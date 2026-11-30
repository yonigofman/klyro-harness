use crate::{
    DeploymentRecord, Error, EventRecord, Evidence, Page, PodEvidence, PodIdentity, PodRecord,
    ReplicaSetRecord,
};
use http::{StatusCode, Uri};
use http_body_util::{BodyExt, Limited};
use k8s_openapi::api::{
    apps::v1::{Deployment, ReplicaSet},
    core::v1::{Event, Namespace, Pod},
};
use kube::{
    Client, Config,
    api::{ListParams, ObjectMeta},
    client::Body,
    config::{KubeConfigOptions, Kubeconfig},
    core::{ObjectList, PartialObjectMeta, Request},
};
use serde::de::DeserializeOwned;
use std::{
    collections::HashSet,
    future::Future,
    io::Read,
    path::{Path, PathBuf},
    sync::{Arc, OnceLock},
    time::{Duration, SystemTime},
};
use tokio::{runtime::Runtime, sync::Mutex};
use tokio_util::task::AbortOnDropHandle;

const LIST_LIMIT: usize = 60;
const COUNT_PAGES: usize = 8;
const BODY_LIMIT: usize = 2 * 1024 * 1024;
const LOG_LIMIT: usize = 12 * 1024;
const WATCH_SECONDS: u64 = 12;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(17);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scope {
    pub context: String,
    pub namespace: String,
}

#[derive(Clone, Debug)]
pub struct ContextChoice {
    pub name: String,
    pub namespace: String,
}

/// Kept in memory. Only a sanitized list of context names leaves the config parser.
pub struct Profile(Kubeconfig);

impl Profile {
    pub fn read(path: &Path) -> Result<Self, Error> {
        let file = std::fs::File::open(path).map_err(|_| Error::Config)?;
        if !file.metadata().map_err(|_| Error::Config)?.is_file() {
            return Err(Error::Config);
        }
        let mut text = String::new();
        file.take(1024 * 1024 + 1)
            .read_to_string(&mut text)
            .map_err(|_| Error::Config)?;
        if text.len() > 1024 * 1024 {
            return Err(Error::Limit);
        }
        Ok(Self(
            Kubeconfig::from_yaml(&text).map_err(|_| Error::Config)?,
        ))
    }

    /// Load the same file list as kubectl. The first definition of a context,
    /// user, cluster or current-context wins.
    pub fn read_default() -> Result<Self, Error> {
        let paths: Vec<_> = std::env::var_os("KUBECONFIG")
            .map(|value| {
                std::env::split_paths(&value)
                    .filter(|p| !p.as_os_str().is_empty())
                    .collect()
            })
            .unwrap_or_default();
        if paths.is_empty() {
            let home = std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" })
                .map(PathBuf::from)
                .ok_or(Error::Config)?;
            return Self::read(&home.join(".kube").join("config"));
        }
        Self::read_config_paths(&paths)
    }

    fn read_config_paths(paths: &[PathBuf]) -> Result<Self, Error> {
        let mut config = Kubeconfig::default();
        for path in paths {
            if !path.try_exists().map_err(|_| Error::Config)? {
                continue;
            }
            config = config
                .merge(Self::read(path)?.0)
                .map_err(|_| Error::Config)?;
        }
        if config.contexts.is_empty() {
            return Err(Error::Config);
        }
        Ok(Self(config))
    }

    pub fn current_context(&self) -> Option<&str> {
        self.0.current_context.as_deref()
    }

    pub fn contexts(&self) -> Vec<ContextChoice> {
        self.0
            .contexts
            .iter()
            .filter_map(|entry| {
                let context = entry.context.as_ref()?;
                if entry.name.trim().is_empty()
                    || entry.name.len() > 128
                    || entry.name.chars().any(char::is_control)
                {
                    return None;
                }
                Some(ContextChoice {
                    name: entry.name.clone(),
                    namespace: context
                        .namespace
                        .as_deref()
                        .filter(|name| namespace_name(name))
                        .unwrap_or("default")
                        .to_owned(),
                })
            })
            .collect()
    }

    pub fn default_scope(&self) -> Option<Scope> {
        let current = self.current_context()?;
        let entry = self
            .0
            .contexts
            .iter()
            .find(|entry| entry.name == current)?
            .context
            .as_ref()?;
        let namespace = entry.namespace.as_deref().unwrap_or("default");
        if current.trim().is_empty()
            || current.len() > 128
            || current.chars().any(char::is_control)
            || !namespace_name(namespace)
        {
            return None;
        }
        Some(Scope {
            context: current.to_owned(),
            namespace: namespace.to_owned(),
        })
    }

    /// A scope fingerprint identifies the default without persisting credential material.
    pub fn default_fingerprint(&self, scope: &Scope) -> Option<String> {
        use sha2::{Digest, Sha256};
        if self.default_scope().as_ref()? != scope {
            return None;
        }
        let context = self
            .0
            .contexts
            .iter()
            .find(|c| c.name == scope.context)?
            .context
            .as_ref()?;
        let cluster = self
            .0
            .clusters
            .iter()
            .find(|c| c.name == context.cluster)?
            .cluster
            .as_ref()?;
        let parts = [
            Some(scope.context.as_str()),
            Some(scope.namespace.as_str()),
            Some(context.cluster.as_str()),
            context.user.as_deref(),
            cluster.server.as_deref(),
            cluster.certificate_authority_data.as_deref(),
            cluster.tls_server_name.as_deref(),
        ];
        let mut digest = Sha256::new();
        for part in parts {
            let bytes = part.unwrap_or_default().as_bytes();
            digest.update((bytes.len() as u64).to_be_bytes());
            digest.update(bytes);
        }
        Some(format!("{:x}", digest.finalize()))
    }

    fn approved_scope(&self, approved: &str) -> Result<Scope, Error> {
        let scope = self.default_scope().ok_or(Error::DefaultChanged)?;
        if self.default_fingerprint(&scope).as_deref() != Some(approved) {
            return Err(Error::DefaultChanged);
        }
        Ok(scope)
    }

    pub async fn connect_approved_default(&self, approved: &str) -> Result<Cluster, Error> {
        self.connect(self.approved_scope(approved)?).await
    }

    pub async fn connect(&self, scope: Scope) -> Result<Cluster, Error> {
        if !namespace_name(&scope.namespace) {
            return Err(Error::Scope);
        }
        let context = self
            .0
            .contexts
            .iter()
            .find(|entry| entry.name == scope.context)
            .and_then(|entry| entry.context.as_ref())
            .ok_or(Error::Scope)?;
        let cluster = self
            .0
            .clusters
            .iter()
            .find(|entry| entry.name == context.cluster)
            .and_then(|entry| entry.cluster.as_ref())
            .ok_or(Error::Config)?;
        let auth = self
            .0
            .auth_infos
            .iter()
            .find(|entry| Some(&entry.name) == context.user.as_ref())
            .and_then(|entry| entry.auth_info.as_ref())
            .ok_or(Error::Authentication)?;
        let endpoint = cluster
            .server
            .as_deref()
            .and_then(|url| url.parse::<Uri>().ok())
            .filter(|uri| {
                uri.scheme_str() == Some("https")
                    && uri
                        .authority()
                        .is_some_and(|host| !host.as_str().contains('@'))
                    && uri.query().is_none()
                    && uri.path() == "/"
            })
            .ok_or(Error::Authentication)?;
        if cluster.insecure_skip_tls_verify == Some(true)
            || cluster.proxy_url.is_some()
            || cluster.certificate_authority.is_some()
            || auth.exec.is_some()
            || auth.auth_provider.is_some()
            || auth.username.is_some()
            || auth.password.is_some()
            || auth.impersonate.is_some()
            || auth.impersonate_groups.is_some()
            || auth.token_file.is_some()
            || auth.client_certificate.is_some()
            || auth.client_key.is_some()
            || (auth.token.is_none()
                && (auth.client_certificate_data.is_none() || auth.client_key_data.is_none()))
        {
            return Err(Error::Authentication);
        }
        let mut config = Config::from_custom_kubeconfig(
            self.0.clone(),
            &KubeConfigOptions {
                context: Some(scope.context.clone()),
                ..KubeConfigOptions::default()
            },
        )
        .await
        .map_err(|_| Error::Authentication)?;
        config.cluster_url = endpoint;
        // The approved identity describes a direct TLS endpoint.
        config.proxy_url = None;
        config.connect_timeout = Some(Duration::from_secs(5));
        config.read_timeout = Some(REQUEST_TIMEOUT);
        config.write_timeout = Some(Duration::from_secs(5));
        let client = Client::try_from(config).map_err(|_| Error::Authentication)?;
        Ok(Cluster {
            scope,
            client,
            rate: Arc::default(),
        })
    }
}

#[derive(Clone)]
pub struct Cluster {
    scope: Scope,
    client: Client,
    rate: Arc<Mutex<Option<tokio::time::Instant>>>,
}

fn runtime() -> Result<&'static Runtime, Error> {
    static RUNTIME: OnceLock<Result<Runtime, std::io::Error>> = OnceLock::new();
    RUNTIME
        .get_or_init(Runtime::new)
        .as_ref()
        .map_err(|_| Error::Unavailable)
}

/// Runs Kubernetes I/O on Tokio and ends the work when its owner drops the future.
pub async fn background<T: Send + 'static>(
    job: impl Future<Output = Result<T, Error>> + Send + 'static,
) -> Result<T, Error> {
    AbortOnDropHandle::new(runtime()?.spawn(job))
        .await
        .map_err(|_| Error::Unavailable)?
}

impl Cluster {
    #[cfg(feature = "test-support")]
    pub fn mock(scope: Scope, handler: impl Fn(&str) -> String + Send + Sync + 'static) -> Self {
        let _runtime = runtime().expect("mock I/O runtime").enter();
        let handler = Arc::new(handler);
        let service = tower::service_fn(move |request: http::Request<Body>| {
            assert_eq!(request.method(), http::Method::GET);
            let body = handler(request.uri().path());
            std::future::ready(Ok::<_, std::io::Error>(http::Response::new(Body::from(
                body.into_bytes(),
            ))))
        });
        let client = Client::new(service, &scope.namespace);
        Self {
            scope,
            client,
            rate: Arc::default(),
        }
    }

    pub fn scope(&self) -> &Scope {
        &self.scope
    }

    fn path(&self, base: &str, collection: &str) -> String {
        format!("{base}/namespaces/{}/{collection}", self.scope.namespace)
    }

    async fn response(&self, path: &str) -> Result<Body, Error> {
        let request = http::Request::get(path)
            .body(Body::empty())
            .map_err(|_| Error::Scope)?;
        self.send_read(request).await
    }

    async fn send_read(&self, request: http::Request<Body>) -> Result<Body, Error> {
        let mut next = self.rate.lock().await;
        if let Some(instant) = *next {
            tokio::time::sleep_until(instant).await;
        }
        *next = Some(tokio::time::Instant::now() + Duration::from_millis(200));
        drop(next);
        let response = self
            .client
            .send(request)
            .await
            .map_err(|_| Error::Unavailable)?;
        match response.status() {
            StatusCode::OK => Ok(response.into_body()),
            StatusCode::UNAUTHORIZED => Err(Error::Unauthorized),
            StatusCode::FORBIDDEN => Err(Error::Forbidden),
            StatusCode::NOT_FOUND | StatusCode::GONE => Err(Error::Missing),
            _ => Err(Error::Unavailable),
        }
    }

    async fn get(&self, path: &str, limit: usize) -> Result<Vec<u8>, Error> {
        tokio::time::timeout(REQUEST_TIMEOUT, async {
            let body = self.response(path).await?;
            let bytes = Limited::new(body, limit)
                .collect()
                .await
                .map_err(body_error)?
                .to_bytes();
            Ok(bytes.to_vec())
        })
        .await
        .map_err(|_| Error::Timeout)?
    }

    async fn json<T: DeserializeOwned>(&self, path: &str) -> Result<T, Error> {
        serde_json::from_slice(&self.get(path, BODY_LIMIT).await?).map_err(|_| Error::Response)
    }

    async fn list<T: DeserializeOwned + Clone>(&self, path: &str) -> Result<Page<T>, Error> {
        let list: ObjectList<T> = self.json(&format!("{path}?limit={LIST_LIMIT}")).await?;
        let partial = list
            .metadata
            .continue_
            .is_some_and(|cursor| !cursor.is_empty())
            || list.items.len() > LIST_LIMIT;
        Ok(Page {
            items: list.items.into_iter().take(LIST_LIMIT).collect(),
            partial,
        })
    }

    /// Count Deployment metadata from a consistent, bounded namespace list.
    pub async fn count_deployments(&self) -> Result<(usize, bool), Error> {
        let path = self.path("/apis/apps/v1", "deployments");
        let endpoint = Request::new(path);
        let mut uids = HashSet::new();
        let mut cursors = HashSet::new();
        let mut params = ListParams::default().limit(LIST_LIMIT as u32);
        for _ in 0..COUNT_PAGES {
            let request = endpoint
                .list_metadata(&params)
                .map_err(|_| Error::Scope)?
                .map(Body::from);
            let page: ObjectList<PartialObjectMeta> =
                tokio::time::timeout(REQUEST_TIMEOUT, async {
                    let body = self.send_read(request).await?;
                    let bytes = Limited::new(body, BODY_LIMIT)
                        .collect()
                        .await
                        .map_err(body_error)?
                        .to_bytes();
                    serde_json::from_slice(&bytes).map_err(|_| Error::Response)
                })
                .await
                .map_err(|_| Error::Timeout)??;
            if page.items.len() > LIST_LIMIT {
                return Err(Error::Limit);
            }
            for object in page.items {
                let (_, uid) =
                    identity(&object.metadata, &self.scope.namespace).ok_or(Error::Response)?;
                if !uids.insert(uid.to_owned()) {
                    return Err(Error::Response);
                }
            }
            match page.metadata.continue_.filter(|cursor| !cursor.is_empty()) {
                None => return Ok((uids.len(), true)),
                Some(cursor) if cursor.len() <= 4096 && cursors.insert(cursor.clone()) => {
                    params = params.continue_token(&cursor);
                }
                Some(_) => return Err(Error::Response),
            }
        }
        Ok((uids.len(), false))
    }

    pub async fn namespaces(&self) -> Result<Page<String>, Error> {
        let page = self.list::<Namespace>("/api/v1/namespaces").await?;
        Ok(Page {
            items: page
                .items
                .into_iter()
                .filter_map(|item| item.metadata.name.filter(|name| namespace_name(name)))
                .collect(),
            partial: page.partial,
        })
    }

    pub async fn deployments(&self) -> Result<Page<DeploymentRecord>, Error> {
        let page = self
            .list::<Deployment>(&self.path("/apis/apps/v1", "deployments"))
            .await?;
        Ok(Page {
            items: page
                .items
                .into_iter()
                .filter_map(|item| self.deployment(item))
                .collect(),
            partial: page.partial,
        })
    }

    pub async fn pod_identities(&self) -> Result<Page<PodIdentity>, Error> {
        let page = self.list::<Pod>(&self.path("/api/v1", "pods")).await?;
        Ok(Page {
            items: page
                .items
                .iter()
                .filter_map(|pod| {
                    let (name, uid) = identity(&pod.metadata, &self.scope.namespace)?;
                    Some(PodIdentity {
                        name: name.to_owned(),
                        uid: uid.to_owned(),
                    })
                })
                .collect(),
            partial: page.partial,
        })
    }

    fn deployment(&self, item: Deployment) -> Option<DeploymentRecord> {
        let (name, uid) = identity(&item.metadata, &self.scope.namespace)?;
        let number = |value: Option<i32>| value.and_then(|n| u32::try_from(n).ok());
        let current = item
            .status
            .as_ref()
            .filter(|status| status.observed_generation >= item.metadata.generation);
        let issue = current
            .and_then(|status| status.conditions.as_ref())
            .and_then(|conditions| {
                let failure = conditions.iter().find(|condition| {
                    (condition.type_ == "ReplicaFailure" && condition.status == "True")
                        || (condition.type_ == "Progressing" && condition.status == "False")
                })?;
                Some(safe_text(
                    failure.reason.as_deref().unwrap_or("Rollout failed"),
                    64,
                ))
            });
        Some(DeploymentRecord {
            name: name.into(),
            uid: uid.into(),
            revision: revision(&item.metadata),
            resource_version: item.metadata.resource_version,
            issue,
            desired: number(item.spec.and_then(|spec| spec.replicas)).unwrap_or(1),
            ready: current.map(|status| number(status.ready_replicas).unwrap_or(0)),
            updated: current.map(|status| number(status.updated_replicas).unwrap_or(0)),
            available: current.map(|status| number(status.available_replicas).unwrap_or(0)),
        })
    }

    pub async fn inspect(&self, name: &str) -> Result<Evidence, Error> {
        self.inspect_deployment(name, None).await
    }

    pub async fn inspect_attached_deployment(
        &self,
        name: &str,
        uid: &str,
    ) -> Result<Evidence, Error> {
        self.inspect_deployment(name, Some(uid)).await
    }

    async fn inspect_deployment(
        &self,
        name: &str,
        expected_uid: Option<&str>,
    ) -> Result<Evidence, Error> {
        if !resource_name(name) {
            return Err(Error::Scope);
        }
        let path = self.path("/apis/apps/v1", "deployments");
        let item: Deployment = self.json(&format!("{path}/{name}")).await?;
        let deployment = self
            .deployment(item)
            .filter(|item| item.name == name)
            .ok_or(Error::Response)?;
        if expected_uid.is_some_and(|uid| uid != deployment.uid) {
            return Err(Error::Missing);
        }
        let raw_sets = self
            .list::<ReplicaSet>(&self.path("/apis/apps/v1", "replicasets"))
            .await?;
        let sets: Vec<_> = raw_sets
            .items
            .iter()
            .filter_map(|item| {
                let (name, uid) = identity(&item.metadata, &self.scope.namespace)?;
                (controller(&item.metadata, "Deployment")? == deployment.uid).then(|| {
                    ReplicaSetRecord {
                        name: name.into(),
                        uid: uid.into(),
                        revision: revision(&item.metadata),
                    }
                })
            })
            .collect();
        let mut owners: HashSet<&str> = sets.iter().map(|set| set.uid.as_str()).collect();
        let raw_pods = self.list::<Pod>(&self.path("/api/v1", "pods")).await?;
        let pods: Vec<_> = raw_pods
            .items
            .into_iter()
            .filter_map(|item| {
                let (name, uid) = identity(&item.metadata, &self.scope.namespace)?;
                let owner = controller(&item.metadata, "ReplicaSet")?;
                if !owners.contains(owner) {
                    return None;
                }
                project_pod(&item, name, uid, owner)
            })
            .collect();
        owners.insert(&deployment.uid);
        owners.extend(pods.iter().map(|pod| pod.uid.as_str()));
        let events = self
            .list::<Event>(&self.path("/api/v1", "events"))
            .await
            .map(|page| Page {
                items: page
                    .items
                    .into_iter()
                    .filter_map(|event| {
                        let object = event.involved_object;
                        if object.namespace.as_deref()? != self.scope.namespace
                            || !owners.contains(object.uid.as_deref()?)
                        {
                            return None;
                        }
                        Some(EventRecord {
                            object: safe_text(object.name.as_deref()?, 253),
                            reason: safe_text(event.reason.as_deref().unwrap_or("Event"), 64),
                            message: safe_text(event.message.as_deref().unwrap_or_default(), 360),
                        })
                    })
                    .collect(),
                partial: page.partial,
            });
        Ok(Evidence {
            scope: self.scope.clone(),
            observed: SystemTime::now(),
            deployment,
            sets: Page {
                items: sets,
                partial: raw_sets.partial,
            },
            pods: Page {
                items: pods,
                partial: raw_pods.partial || raw_sets.partial,
            },
            events,
        })
    }

    pub async fn inspect_attached_pod(&self, name: &str, uid: &str) -> Result<PodEvidence, Error> {
        if !resource_name(name) {
            return Err(Error::Scope);
        }
        let path = self.path("/api/v1", "pods");
        let item: Pod = self.json(&format!("{path}/{name}")).await?;
        if identity(&item.metadata, &self.scope.namespace) != Some((name, uid)) {
            return Err(Error::Missing);
        }
        let owner = controller(&item.metadata, "ReplicaSet").unwrap_or_default();
        let pod = project_pod(&item, name, uid, owner).ok_or(Error::Response)?;
        Ok(PodEvidence {
            scope: self.scope.clone(),
            observed: SystemTime::now(),
            pod,
        })
    }

    pub async fn pod_log(&self, pod: &PodRecord, container: &str) -> Result<String, Error> {
        if !resource_name(&pod.name)
            || !namespace_name(container)
            || !pod.containers.iter().any(|name| name == container)
        {
            return Err(Error::Scope);
        }
        let path = self.path("/api/v1", "pods");
        let current: Pod = self.json(&format!("{path}/{}", pod.name)).await?;
        if identity(&current.metadata, &self.scope.namespace)
            != Some((pod.name.as_str(), pod.uid.as_str()))
        {
            return Err(Error::Missing);
        }
        let bytes = self.get(&format!(
            "{path}/{}/log?container={container}&tailLines=40&limitBytes={LOG_LIMIT}&timestamps=true", pod.name
        ), LOG_LIMIT).await?;
        let text = String::from_utf8_lossy(&bytes);
        Ok(text
            .lines()
            .rev()
            .take(40)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .map(|line| safe_text(line, 300))
            .collect::<Vec<_>>()
            .join("\n"))
    }

    /// Wait for the first change after the revision in the current observation.
    pub async fn wait_for_change(&self, deployment: &DeploymentRecord) -> Result<bool, Error> {
        let name = deployment.name.as_str();
        if !resource_name(name) {
            return Err(Error::Scope);
        }
        let version = deployment
            .resource_version
            .as_deref()
            .filter(|version| {
                !version.is_empty()
                    && version.len() <= 128
                    && version.bytes().all(|b| b.is_ascii_alphanumeric())
            })
            .ok_or(Error::Response)?;
        let path = self.path("/apis/apps/v1", "deployments");
        let request = format!(
            "{path}?watch=true&fieldSelector=metadata.name%3D{name}&resourceVersion={version}&timeoutSeconds={WATCH_SECONDS}"
        );
        tokio::time::timeout(REQUEST_TIMEOUT, async {
            let mut body = Limited::new(self.response(&request).await?, BODY_LIMIT);
            let mut line = Vec::new();
            while let Some(frame) = body.frame().await {
                let Ok(data) = frame.map_err(body_error)?.into_data() else {
                    continue;
                };
                for part in data.split_inclusive(|byte| *byte == b'\n') {
                    line.extend_from_slice(part);
                    if !part.ends_with(b"\n") {
                        continue;
                    }
                    let frame: serde_json::Value =
                        serde_json::from_slice(&line).map_err(|_| Error::Response)?;
                    match frame["type"].as_str() {
                        Some("ADDED" | "MODIFIED" | "DELETED")
                            if frame["object"]["metadata"]["name"] == name
                                && frame["object"]["metadata"]["namespace"]
                                    == self.scope.namespace =>
                        {
                            return Ok(true);
                        }
                        Some("BOOKMARK") => {}
                        Some("ERROR") if frame["object"]["code"] == 410 => {
                            return Err(Error::Missing);
                        }
                        Some("ERROR") => return Err(Error::Unavailable),
                        _ => return Err(Error::Response),
                    }
                    line.clear();
                }
            }
            if line.is_empty() {
                Ok(false)
            } else {
                Err(Error::Response)
            }
        })
        .await
        .map_err(|_| Error::Timeout)?
    }
}

fn project_pod(item: &Pod, name: &str, uid: &str, owner: &str) -> Option<PodRecord> {
    let status = item.status.as_ref()?;
    let containers = item.spec.as_ref().map_or_else(Vec::new, |spec| {
        spec.containers
            .iter()
            .map(|c| c.name.clone())
            .filter(|name| namespace_name(name))
            .collect()
    });
    let ready = status.conditions.as_ref().and_then(|conditions| {
        let condition = conditions.iter().find(|c| c.type_ == "Ready")?;
        match condition.status.as_str() {
            "True" => Some(true),
            "False" => Some(false),
            _ => None,
        }
    });
    let statuses = status.container_statuses.as_deref().unwrap_or_default();
    let reason = statuses
        .iter()
        .filter_map(|c| {
            let state = c.state.as_ref()?;
            state
                .waiting
                .as_ref()
                .and_then(|w| w.reason.as_deref())
                .or_else(|| state.terminated.as_ref().and_then(|t| t.reason.as_deref()))
        })
        .find(|reason| !reason.is_empty());
    Some(PodRecord {
        name: name.into(),
        uid: uid.into(),
        owner_uid: owner.into(),
        ready,
        phase: safe_text(status.phase.as_deref().unwrap_or("Unknown"), 40),
        reason: reason.map(|text| safe_text(text, 64)),
        restarts: statuses.iter().fold(0u32, |total, c| {
            total.saturating_add(u32::try_from(c.restart_count).unwrap_or(0))
        }),
        containers,
    })
}

fn body_error(error: Box<dyn std::error::Error + Send + Sync>) -> Error {
    if error.is::<http_body_util::LengthLimitError>() {
        Error::Limit
    } else {
        Error::Unavailable
    }
}

fn identity<'a>(meta: &'a ObjectMeta, namespace: &str) -> Option<(&'a str, &'a str)> {
    (meta.namespace.as_deref()? == namespace)
        .then_some((
            meta.name.as_deref().filter(|name| resource_name(name))?,
            meta.uid.as_deref()?,
        ))
        .filter(|(_, uid)| !uid.is_empty() && uid.len() <= 128)
}

fn controller<'a>(meta: &'a ObjectMeta, kind: &str) -> Option<&'a str> {
    meta.owner_references
        .as_ref()?
        .iter()
        .find(|r| r.kind == kind && r.api_version == "apps/v1" && r.controller == Some(true))
        .map(|r| r.uid.as_str())
}

fn revision(meta: &ObjectMeta) -> Option<String> {
    let value = meta
        .annotations
        .as_ref()?
        .get("deployment.kubernetes.io/revision")?;
    value.parse::<u64>().ok().map(|n| n.to_string())
}

fn namespace_name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 63
        && value.as_bytes()[0].is_ascii_alphanumeric()
        && value.as_bytes()[value.len() - 1].is_ascii_alphanumeric()
        && value
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn resource_name(value: &str) -> bool {
    value.len() <= 253 && value.split('.').all(namespace_name)
}

fn safe_text(value: &str, chars: usize) -> String {
    let lower = value.to_ascii_lowercase();
    if [
        "authorization",
        "bearer ",
        "password",
        "secret",
        "token",
        "api_key",
        "apikey",
        "api-key",
        "private key",
        "client-key-data",
        "client-certificate-data",
        "sk-",
        "ghp_",
        "github_pat_",
        "akia",
        "://",
    ]
    .iter()
    .any(|marker| lower.contains(marker))
    {
        return "[redacted]".into();
    }
    value
        .chars()
        .filter(|c| !c.is_control())
        .take(chars)
        .collect()
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
