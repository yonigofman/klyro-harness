#!/usr/bin/env python3
"""Local peer for the subscription protocol and desktop tests. Makes no network requests."""
import json
import os
from pathlib import Path
import sys
import time

home = Path(os.environ["CODEX_HOME"])
signed_in = home / "signed-in"
scoped = []

def send(message):
    print(json.dumps(message), flush=True)

def notify(method, params):
    send({"method": method, "params": params})

for line in sys.stdin:
    request = json.loads(line)
    method = request["method"]
    params = request.get("params")
    if "id" not in request:
        assert method == "initialized"
        continue
    request_id = request["id"]
    if method == "initialize":
        assert params["capabilities"]["experimentalApi"]
        result = {"userAgent": "klyro/test"}
    elif method == "account/read":
        account = {"type": "chatgpt"} if signed_in.exists() else None
        result = {"account": account}
    elif method == "account/login/start":
        assert params == {"type": "chatgpt"}
        result = {"type": "chatgpt", "loginId": "local-test", "authUrl": "https://auth.openai.com/test"}
        # Exercise a notification arriving before the original response.
        notify("account/login/completed", {"loginId": "wrong", "success": False})
        signed_in.touch()
        notify("account/login/completed", {"loginId": "local-test", "success": True})
    elif method == "account/logout":
        signed_in.unlink(missing_ok=True)
        result = {}
    elif method == "model/list":
        assert signed_in.exists()
        def model(key, name, default):
            return {"id":key, "model":key, "displayName":name, "hidden": False, "isDefault":default,
                    "defaultReasoningEffort":"medium", "inputModalities":["text"],
                    "supportedReasoningEfforts":[{"reasoningEffort":"medium"},{"reasoningEffort":"high"}]}
        if not params.get("cursor"):
            result = {"data":[model("fixture-v2","Stream model",True)], "nextCursor":"more"}
        else:
            assert params["cursor"] == "more"
            result = {"data":[model("fixture-small","Another model",False)], "nextCursor":None}
    elif method == "thread/start":
        assert params["ephemeral"] and params["environments"] == []
        assert params["permissions"] == "klyro"
        scoped = params["dynamicTools"]
        if scoped:
            inventory = scoped[0]
            assert inventory["name"] == "kubernetes_deployment_count"
            assert inventory["inputSchema"]["properties"] == {}
            assert not inventory["inputSchema"]["additionalProperties"]
            if len(scoped) > 1:
                attached = scoped[1]
                assert attached["name"] == "kubernetes_status"
                assert attached["type"] == "function"
                maximum = attached["inputSchema"]["properties"]["resource"]["maximum"]
                assert maximum > 0
                assert not attached["inputSchema"]["additionalProperties"]
        assert Path(params["cwd"]).resolve() == Path.cwd()
        assert Path.cwd() != home
        assert params["model"] in ("fixture-v2","fixture-small")
        (home / "model").write_text(params["model"])
        result = {"model":params["model"], "thread": {"id": "th"}, "modelProvider": "openai", "approvalPolicy": "never",
                  "sandbox": {"type": "readOnly", "networkAccess": False},
                  "activePermissionProfile": {"id": "klyro"}}
    elif method == "turn/start":
        assert signed_in.exists()
        assert params["threadId"] == "th" and params["environments"] == []
        (home / "effort").write_text(params["effort"] or "")
        text = params["input"][0]["text"]
        (home / "received").write_text(text)
        event = {"threadId": "th", "turnId": "turn", "itemId": "answer"}
        if text == "oversized":
            print("x" * 270000, flush=True)
            continue
        if text == "approval":
            send({"id": 100, "method": "item/commandExecution/requestApproval", "params": {}})
            continue
        if len(scoped) == 1:
            def count(request_id, arguments):
                send({"id": request_id, "method": "item/tool/call", "params": {
                    "threadId": "th", "turnId": "turn", "callId": str(request_id),
                    "tool": "kubernetes_deployment_count", "arguments": arguments
                }})
            count("override", {"namespace": "outside-scope"})
            send({"id": request_id, "result": {"turn": {"id": "turn"}}})
            rejected = json.loads(sys.stdin.readline())
            assert rejected["id"] == "override" and not rejected["result"]["success"]
            count("deployments", {})
            accepted = json.loads(sys.stdin.readline())
            assert accepted["id"] == "deployments" and accepted["result"]["success"]
            observation = accepted["result"]["contentItems"][0]["text"]
            (home / "namespace-observation").write_text(observation)
            count_result = json.loads(observation)["observation"]
            assert count_result["complete"]
            notify("item/completed", {**event, "item": {"type": "agentMessage", "id": "answer",
                "text": f'There are {count_result["count"]} Deployments in the connected namespace.'}})
            notify("turn/completed", {"threadId": "th", "turn": {"id": "turn", "status": "completed"}})
            continue
        if scoped:
            def invoke(request_id, tool, resource):
                send({"id": request_id, "method": "item/tool/call", "params": {
                    "threadId": "th", "turnId": "turn", "callId": str(request_id),
                    "tool": tool, "arguments": {"resource": resource},
                }})
            # Race one request with the turn response, then try an unregistered name.
            invoke("outside", "kubernetes_status", maximum + 1)
            send({"id": request_id, "result": {"turn": {"id": "turn"}}})
            denied = json.loads(sys.stdin.readline())
            assert denied["id"] == "outside" and not denied["result"]["success"]
            invoke("unknown", "unregistered", 1)
            denied = json.loads(sys.stdin.readline())
            assert denied["id"] == "unknown" and not denied["result"]["success"]
            invoke("status", "kubernetes_status", 1)
            accepted = json.loads(sys.stdin.readline())
            assert accepted["id"] == "status" and accepted["result"]["success"]
            evidence = accepted["result"]["contentItems"][0]["text"]
            (home / "tool-observation").write_text(evidence)
            notify("item/completed", {**event, "item": {
                "type": "agentMessage", "id": "answer",
                "text": "The attached resource is not fully ready. See the Kubernetes observation.",
            }})
            notify("turn/completed", {"threadId": "th", "turn": {"id": "turn", "status": "completed"}})
            continue
        notify("item/agentMessage/delta", {**event, "turnId": "foreign", "delta": "IGNORE"})
        if text == "wait":
            (home / "waiting-pid").write_text(str(os.getpid()))
        notify("item/agentMessage/delta", {**event, "delta": "Hello"})
        send({"id": request_id, "result": {"turn": {"id": "turn"}}})
        if text == "wait":
            time.sleep(20)
        if text == "quota":
            notify("turn/completed", {"threadId": "th", "turn": {"id": "turn", "status": "failed",
                   "error": {"codexErrorInfo": "usageLimitExceeded"}}})
            continue
        notify("item/completed", {**event, "item": {"type": "agentMessage", "id": "answer", "text": "Hello world"}})
        notify("turn/completed", {"threadId": "th", "turn": {"id": "turn", "status": "completed"}})
        continue
    else:
        raise AssertionError(method)
    send({"id": request_id, "result": result})
