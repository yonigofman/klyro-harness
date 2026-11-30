"""Return control to dev.sh if a native child crashes while dx keeps serving."""

import re
import signal
import subprocess
import sys


def main():
    # DX 0.7.10 emits a timestamp, level and OS with its native child status.
    ansi = re.compile(r"\x1b\[[0-9;]*m")
    crash = re.compile(r"^\s*\d+(?:\.\d+)?s\s+(?:INFO|ERROR|WARN)\s+Application \[[^\]]+\] exited with error:")
    with subprocess.Popen(
        sys.argv[1:], stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
        text=True, errors="replace",
    ) as server:
        def stop(signum, _frame):
            raise SystemExit(128 + signum)

        signal.signal(signal.SIGTERM, stop)
        signal.signal(signal.SIGINT, stop)
        try:
            for line in server.stdout:
                print(line, end="", flush=True)
                if crash.match(ansi.sub("", line)):
                    return 1
            return server.wait()
        finally:
            if server.poll() is None:
                server.terminate()
                try:
                    server.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    server.kill()


if __name__ == "__main__":
    sys.exit(main())
