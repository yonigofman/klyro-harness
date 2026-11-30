use super::*;

#[test]
fn browser_login_accepts_only_official_https_origins() {
    for url in [
        "https://auth.openai.com/oauth/authorize?state=sample",
        "https://chatgpt.com/connect",
    ] {
        assert!(browser_login_url(url));
    }
    for url in [
        "https://auth.openai.com.example.com/login",
        "https://auth.openai.com@elsewhere.org/",
        "http://auth.openai.com/",
        "file:///dev/null",
        "https://chatgpt.com:8443/login",
        "https://elsewhere.org\\@chatgpt.com/",
    ] {
        assert!(!browser_login_url(url));
    }
}

#[cfg(unix)]
fn mock(home: &tempfile::TempDir) -> Backend {
    Backend::with_executable(
        home.path().to_owned(),
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/support/app_server.py"),
    )
}

#[cfg(unix)]
#[test]
fn login_and_logout_are_correlated_and_content_streams_once() {
    futures::executor::block_on(async {
        let home = tempfile::tempdir().unwrap();
        let backend = mock(&home);
        assert!(!backend.signed_in().await.unwrap());
        assert!(matches!(
            backend
                .provider("fixture-v2", Some("medium"))
                .next("hello", None)
                .await,
            Err(Failure::SignIn)
        ));
        let Login::Browser(login) = backend.begin_login().await.unwrap() else {
            panic!("expected browser login")
        };
        assert_eq!(login.url(), "https://auth.openai.com/test");
        login.finish().await.unwrap();
        assert!(matches!(
            backend.begin_login().await.unwrap(),
            Login::Connected
        ));
        let mut provider = backend.provider("fixture-v2", Some("medium"));
        assert!(matches!(provider.next("hello",None).await,Ok(Step::TextDelta(s)) if s=="Hello"));
        assert!(matches!(provider.next("hello",None).await,Ok(Step::TextDelta(s)) if s==" world"));
        assert!(matches!(
            provider.next("hello", None).await,
            Ok(Step::Finish)
        ));
        backend.logout().await.unwrap();
        assert!(!backend.signed_in().await.unwrap());
    });
}

#[cfg(unix)]
#[test]
fn rejects_oversized_frames_and_server_tools_and_reports_plan_limits() {
    futures::executor::block_on(async {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(home.path().join("signed-in"), "").unwrap();
        let backend = mock(&home);
        for (prompt, error) in [
            ("oversized", Failure::Size),
            ("approval", Failure::Provider),
        ] {
            assert!(
                matches!(backend.provider("fixture-v2",Some("medium")).next(prompt,None).await,Err(e) if e==error)
            );
        }
        let mut provider = backend.provider("fixture-v2", Some("medium"));
        assert!(matches!(
            provider.next("quota", None).await,
            Ok(Step::TextDelta(_))
        ));
        assert!(matches!(
            provider.next("quota", None).await,
            Err(Failure::UsageLimit)
        ));
    });
}

#[cfg(unix)]
#[test]
fn cancellation_drops_the_pipe_and_stops_the_active_child() {
    use klyro_agent::{CancellationToken, EventKind, Limits, Request, RunId, run};
    futures::executor::block_on(async {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(home.path().join("signed-in"), "").unwrap();
        let cancel = CancellationToken::new();
        let mut provider = mock(&home).provider("fixture-v2", Some("medium"));
        let result = run(
            Request {
                id: RunId {
                    session: 1,
                    turn: 1,
                },
                question: "wait",
            },
            &mut provider,
            &[],
            Limits::default(),
            &cancel,
            |event| {
                if matches!(event.kind, EventKind::AnswerDelta(_)) {
                    cancel.cancel();
                }
            },
        )
        .await;
        assert_eq!(result, Err(Failure::Cancelled));
        let pid = std::fs::read_to_string(home.path().join("waiting-pid")).unwrap();
        drop(provider);
        for _ in 0..100 {
            if !std::process::Command::new("kill")
                .args(["-0", &pid])
                .stderr(std::process::Stdio::null())
                .status()
                .unwrap()
                .success()
            {
                return;
            }
            async_io::Timer::after(Duration::from_millis(10)).await;
        }
        panic!("the cancelled child was still running")
    });
}

#[test]
#[ignore = "manual compatibility check with an installed Codex CLI"]
fn installed_binary_supports_isolated_browser_login() {
    futures::executor::block_on(async {
        let home = tempfile::tempdir().unwrap();
        let backend = Backend::installed(home.path().to_owned());
        assert!(!backend.signed_in().await.unwrap());
        let Login::Browser(login) = backend.begin_login().await.unwrap() else {
            panic!("expected a fresh login")
        };
        assert!(browser_login_url(login.url()));
        // No browser is opened, credential supplied or inference requested.
    });
}

#[test]
#[ignore = "compatibility check with the installed Codex CLI, no model turn"]
fn installed_binary_accepts_scoped_tool_registration() {
    futures::executor::block_on(async {
        let home = tempfile::tempdir().unwrap();
        let mut client = Client::open(&Backend::installed(home.path().to_owned()))
            .await
            .unwrap();
        let tools = dynamic_tools(
            &[ScopedRead {
                name: "kubernetes_deployment_count",
                description: "Count Deployments in the connected namespace.",
                target: ReadTarget::CurrentNamespace,
            }],
            0,
        );
        assert_eq!(tools.len(), 1);
        let response = client
            .call(
                "thread/start",
                json!({
                    "ephemeral": true, "cwd": client.cwd(),
                    "permissions": "klyro", "approvalPolicy": "never", "environments": [],
                    "modelProvider": "openai", "dynamicTools": tools,
                }),
            )
            .await
            .unwrap();
        assert!(response["thread"]["id"].is_string());
        assert_eq!(response["sandbox"]["networkAccess"], false);
        assert_eq!(response["activePermissionProfile"]["id"], "klyro");
    });
}
