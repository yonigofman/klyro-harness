#!/usr/bin/env python3
"""Local peer for the subscription protocol and desktop tests. Makes no network requests."""
import json
import os
from pathlib import Path
import sys
import time

home = Path(os.environ["CODEX_HOME"])
signed_in = home / "signed-in"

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
        assert params["permissions"] == "klyro" and params["dynamicTools"] == []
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
