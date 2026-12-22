# Security-Hardening Open-Source Contributions to Stakpak (Acquired by Vercel)

**Live:** https://github.com/stakpak/agent/pull/354 · **Code:** https://github.com/stakpak/agent · **Skills proven:** Rust, Model Context Protocol (MCP), Security, AI agents, Docker, Kubernetes, Linux, Git, CI/CD

## The story
**Context.** Contributed to Stakpak's open-source Rust AI DevOps agent used across CLI/TUI and Model Context Protocol (MCP) environments (later acquired by Vercel).

**My role and constraints.** External open-source contributor diagnosing edge-case concurrency bugs, tightening credential security, and expanding Rust MCP integration examples under upstream maintainer review.

**Key decisions.**
1. **Actor-model concurrency via Tokio channels (PR #354):** Re-architected secret redaction to isolate mutable redaction state behind Tokio channels so concurrent worker tasks sanitize outputs without data races.
2. **Test isolation & security hardening (PRs #375, #377, #390):** Replaced default home-directory test paths with temporary `config.store_path` directories, strengthened password security, and added a Rust MCP client integration example.

**What went wrong.** [ask: describe the exact concurrency bug or failure mode reproduced before PR #354]

**Result.** Delivered 6+ merged pull requests into upstream `stakpak/agent` production releases.

## The evidence
- PR #354: https://github.com/stakpak/agent/pull/354
- All merged PRs: https://github.com/stakpak/agent/pulls?q=is%3Apr+author%3Aabd0-omar+is%3Amerged
- PR #390 (Rust MCP client integration), PR #377 (password security), PR #375 (test path isolation)
