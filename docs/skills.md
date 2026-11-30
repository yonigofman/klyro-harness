# Coding agent skills

Custom Klyro skills live in .agents/skills and are tracked in Git. The lock manifest pins complete upstream skill directories, including references and assets. The Emil design engineering skill is vendored with its license; other packs are installed locally rather than duplicating large upstream assets in this public repository.

## Install

Review the pinned upstream contents and licenses before enabling third-party skills. Requires Python 3 and Git with sparse checkout support. From the repository root:

    python3 scripts/install-skills.py --list
    python3 scripts/install-skills.py
    python3 scripts/install-skills.py --all

The default installs GPUI Kit (coding and design), Impeccable, Unslop, Taste, Apollo Rust Best Practices and Kubernetes. The optional pack adds alternate GPUI references, Zed benchmarking, selected Actionbook Rust guidance, Anthropic frontend design, Addy Osmani frontend engineering and infrastructure security/operations. Full folders are copied without executing upstream scripts. Existing directories are never overwritten. Generated third-party directories are ignored by Git. Restart the coding agent if it needs to rediscover skills. For agents that don't discover .agents/skills, configure that directory or use the agent's supported project skill location.

## Usage and precedence

Klyro's AGENTS.md, DESIGN.md and local skills control architecture, visual identity and safety. GPUI Kit is the primary UI reference; alternative GPUI skills are supplemental and may be outdated. Design skills overlap: use one main reviewer per pass. Treat browser, CSS and React guidance as web-specific. Never copy credentials or run third-party commands without inspecting them.

## Sources

- [longbridge/gpui-kit](https://github.com/longbridge/gpui-kit/tree/ae1551f29f254d98b385ee7555914473116b58c6) — core
- [AprilNEA/gpui-skills](https://github.com/AprilNEA/gpui-skills/tree/3961d8cb27c345c04b592e79794eff0d278865ed) — optional
- [onehr/gpui-skills](https://github.com/onehr/gpui-skills/tree/eb7aa9c15b3b8e75f91ad59f59d9fc1947f28438) — optional
- [zed-industries/zed](https://github.com/zed-industries/zed/tree/90044a96850417fc8ffa2c119d092f7e797f47c9) — optional
- [pbakaus/impeccable](https://github.com/pbakaus/impeccable/tree/89dd7ea1627fa5a68fc528212293fa9e46ee8972) — core
- [heydamir/unslop](https://github.com/heydamir/unslop/tree/620163eedb3529d9cd23a3994ed8d287d06f760d) — core
- [Leonxlnx/taste-skill](https://github.com/Leonxlnx/taste-skill/tree/952435f63acece7d2fcb4b4d3c1786c1c43603e0) — core
- [emilkowalski/skills](https://github.com/emilkowalski/skills/tree/cdc447ac47ade70daa931b5134a56f9ba0b26e95) — vendored
- [apollographql/skills](https://github.com/apollographql/skills/tree/2242854d8a4de5538d53dda1e16ea37461a17b75) — core
- [actionbook/rust-skills](https://github.com/actionbook/rust-skills/tree/5c40d3ad785193231b7d0dbfb8e1eb447e5edd94) — optional
- [magnus919/agent-skills](https://github.com/magnus919/agent-skills/tree/13a9d2cf7fa17099b6cd2c620eb777d840d38734) — core
- [anthropics/skills](https://github.com/anthropics/skills/tree/e4bb5d960d87126ff3b3a8af1a104b7db67560ba) — optional
- [addyosmani/agent-skills](https://github.com/addyosmani/agent-skills/tree/e997ac5b9a74eab332d5e9793bb38a38c8cfdd74) — optional
- [iacavd/devops-security-agent-skills](https://github.com/iacavd/devops-security-agent-skills/tree/0365f57a079b1332f95cf26e31dd2d5332a8399f) — optional

The previously suggested terraphim/terraphim-skills repository could not be resolved through GitHub, so it is not included. Other unverified recommendations are omitted. Review licensing before redistribution; local installation is not a grant of redistribution rights.

## Cross-agent portability

The canonical skill directory is .agents/skills. Coding agents that do not automatically discover it should read the relevant SKILL.md directly, or configure their native skill discovery locally. Do not maintain separate vendor-specific copies of the instructions. CLAUDE.md imports AGENTS.md; Codex and other agents can read AGENTS.md directly. Skill availability can differ between environments; record missing skills in the checkpoint rather than blocking unrelated development.
