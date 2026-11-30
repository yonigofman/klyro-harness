//! One account connection for all session composers. Codex owns the browser login and its credentials.
use super::{Model, Provider};
use gpui_kit::{prelude::*, *};
use klyro_codex::{Backend, Error, Login};

pub(super) struct Shared(Entity<Account>);
impl Global for Shared {}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum State {
    Unknown,
    Checking,
    SignedOut,
    Connecting,
    Connected,
    Error(&'static str),
}

pub(crate) struct Account {
    pub state: State,
    backend: Option<Backend>,
    models: Vec<Model>,
    task: Option<Task<()>>,
}

impl Account {
    pub(crate) fn shared(cx: &mut App) -> Entity<Self> {
        if !cx.has_global::<Shared>() {
            let backend = crate::prefs::get(cx)
                .path()
                .and_then(|p| p.parent())
                .map(|dir| Backend::installed(dir.join("codex")));
            let account = cx.new(|_| Self {
                backend,
                models: vec![],
                state: State::Unknown,
                task: None,
            });
            cx.set_global(Shared(account));
        }
        cx.global::<Shared>().0.clone()
    }

    pub(crate) fn models(&self, provider: Provider) -> &[Model] {
        match provider {
            Provider::ChatGpt => &self.models,
            Provider::Demo => &crate::fixtures::DEMO_MODELS,
        }
    }

    pub(crate) fn backend(cx: &App) -> Option<Backend> {
        let account = cx.global::<Shared>().0.read(cx);
        if account.state == State::Connected {
            account.backend.clone()
        } else {
            None
        }
    }

    #[cfg(test)]
    pub(crate) fn use_test_backend(backend: Backend, cx: &mut App) {
        Self::shared(cx).update(cx, |a, cx| {
            a.backend = Some(backend);
            a.set(State::Unknown, cx);
        });
    }

    pub(crate) fn check(&mut self, cx: &mut Context<Self>) {
        if self.state != State::Unknown {
            return;
        }
        let Some(backend) = self.backend.clone() else {
            self.set(State::SignedOut, cx);
            return;
        };
        self.set(State::Checking, cx);
        let job = cx.background_spawn(async move { backend.signed_in().await });
        self.task = Some(cx.spawn(async move |this, cx| {
            let result = job.await;
            let _ = this.update(cx, |this, cx| this.resolved(result, cx));
        }));
    }

    fn set(&mut self, state: State, cx: &mut Context<Self>) {
        self.state = state;
        cx.notify();
    }
    fn resolved(&mut self, result: Result<bool, Error>, cx: &mut Context<Self>) {
        self.models.clear();
        if matches!(result, Ok(true)) {
            let Some(backend) = self.backend.clone() else {
                self.set(State::SignedOut, cx);
                return;
            };
            self.set(State::Checking, cx);
            let load = cx.background_spawn(async move { backend.models().await });
            self.task = Some(cx.spawn(async move |this, cx| {
                let result = load.await;
                let _ = this.update(cx, |this, cx| match result {
                    Ok(models) if !models.is_empty() => {
                        this.models = models
                            .into_iter()
                            .map(|info| Model {
                                provider: Provider::ChatGpt,
                                info: info.into(),
                            })
                            .collect();
                        this.set(State::Connected, cx);
                    }
                    Ok(_) => this.set(
                        State::Error("This account has no available text models."),
                        cx,
                    ),
                    Err(Error::SignIn) => this.set(State::SignedOut, cx),
                    Err(e) => this.set(State::Error(e.message()), cx),
                });
            }));
        } else {
            self.set(
                result
                    .err()
                    .map_or(State::SignedOut, |e| State::Error(e.message())),
                cx,
            );
        }
    }

    pub(crate) fn expired(cx: &mut App) {
        let account = Self::shared(cx);
        account.update(cx, |a, cx| a.resolved(Ok(false), cx));
    }

    pub(crate) fn activate(&mut self, cx: &mut Context<Self>) {
        if self.state == State::Connecting {
            self.task.take();
            self.set(State::Unknown, cx);
            self.check(cx);
            return;
        }
        if self.state == State::Checking {
            return;
        }
        let Some(backend) = self.backend.clone() else {
            self.set(
                State::Error("Account sign-in needs a local Klyro profile."),
                cx,
            );
            return;
        };
        if self.state == State::Connected {
            self.set(State::Checking, cx);
            let job = cx.background_spawn(async move { backend.logout().await.map(|_| false) });
            self.task = Some(cx.spawn(async move |this, cx| {
                let result = job.await;
                let _ = this.update(cx, |this, cx| this.resolved(result, cx));
            }));
        } else {
            self.set(State::Connecting, cx);
            let job = cx.background_spawn(async move { backend.begin_login().await });
            self.task = Some(cx.spawn(async move |this, cx| {
                let result = match job.await {
                    Ok(Login::Connected) => Ok(true),
                    Ok(Login::Browser(login)) => {
                        cx.update(|cx| cx.open_url(login.url()));
                        cx.background_spawn(async move { login.finish().await })
                            .await
                            .map(|_| true)
                    }
                    Err(e) => Err(e),
                };
                let _ = this.update(cx, |this, cx| this.resolved(result, cx));
            }));
        }
    }
}
