#!/usr/bin/env python3
"""Install reviewed, pinned third-party skill directories locally; never run their scripts."""
import argparse
import json
from pathlib import Path
import shutil
import subprocess
import tempfile

ROOT = Path(__file__).resolve().parents[1]
DEST = ROOT / ".agents" / "skills"

def git(repo, *args):
    return subprocess.check_output(
        ["git", "-C", str(repo), "-c", "core.hooksPath=" + str(repo / "disabled-hooks"), *args],
        text=True,
    ).strip()

def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--all", action="store_true", help="include optional packs")
    parser.add_argument("--list", action="store_true", help="list pinned sources without downloading")
    args = parser.parse_args()
    sources = json.loads((ROOT / "skills.lock.json").read_text())["sources"]
    selected = [s for s in sources if s["group"] == "core" or (args.all and s["group"] == "optional")]
    if args.list:
        for s in sources:
            print(s["group"], s["repo"], s["revision"], ", ".join(s["paths"]))
        return
    DEST.mkdir(parents=True, exist_ok=True)
    for source in selected:
        pending = []
        for path in source["paths"]:
            target = DEST / Path(path).name
            if target.exists() or target.is_symlink():
                print(f"Skip existing {target.name}; review and remove manually to reinstall.")
            else:
                pending.append((path, target))
        if not pending:
            continue
        with tempfile.TemporaryDirectory(prefix="klyro-skills-") as tmp:
            checkout = Path(tmp)
            git(checkout, "init", "-q")
            git(checkout, "remote", "add", "origin", "https://github.com/" + source["repo"] + ".git")
            git(checkout, "fetch", "--depth=1", "--filter=blob:none", "origin", source["revision"])
            if git(checkout, "rev-parse", "FETCH_HEAD") != source["revision"]:
                raise RuntimeError("Upstream revision mismatch")
            git(checkout, "sparse-checkout", "init", "--cone")
            git(checkout, "sparse-checkout", "set", "--", *[p for p, _ in pending])
            git(checkout, "checkout", "--detach", "FETCH_HEAD")
            for path, target in pending:
                src = checkout / path
                if not (src / "SKILL.md").is_file() or any(p.is_symlink() for p in src.rglob("*")):
                    raise RuntimeError(f"Missing skill or unsupported symlink: {path}")
                if target.exists() or target.is_symlink():
                    raise RuntimeError(f"Refusing to overwrite {target}")
                shutil.copytree(src, target)
                notices = target / ".upstream-notices"
                notices.mkdir(exist_ok=True)
                for license_file in checkout.iterdir():
                    if license_file.is_file() and not license_file.is_symlink() and license_file.name.upper().startswith(("LICENSE", "NOTICE", "COPYING")):
                        shutil.copy2(license_file, notices / license_file.name)
                (notices / "SOURCE.txt").write_text(
                    source["repo"] + "\n" + source["revision"] + "\n" + path + "\n",
                    encoding="utf-8",
                )
                print(f"Installed {target.name}")

if __name__ == "__main__":
    main()
