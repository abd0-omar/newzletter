# Newsletter Email API & Async Delivery Worker (`newzletter`)

**Live:** https://talga.dev · **Code:** https://github.com/abd0-omar/newzletter · **Skills proven:** Rust, SQL, REST APIs, Redis, Docker, CI/CD, Git, Testing, Observability, HTML

## The story
**Context.** Built a production-ready newsletter backend and portfolio host inspired by *Zero to Production in Rust*, adapted for low-cost self-hosted operation on Fly.io powering `talga.dev`.

**My role and constraints.** Solo author. Target hosting budget under $5/month on Fly.io with durable persistence, bot protection, race-safe publishing, and full integration test coverage.

**Key decisions.**
1. **Axum + SQLite + Litestream instead of Actix-Web + managed Postgres:** Replaced managed Postgres with WAL-tuned SQLite continuously replicated to S3 via Litestream to run inside Fly.io's low-cost tier with auto-stop/auto-start machines.
2. **Transactional idempotency keys:** Persisted full HTTP responses inside the SQLite transaction (`INSERT ... ON CONFLICT DO NOTHING`) so concurrent duplicate newsletter publishes either execute once or replay the cached response.
3. **Async delivery queue worker:** Split HTTP request handling from bulk Postmark email dispatch via a Tokio background worker task polling a transactional delivery queue.

**What went wrong.** [ask: one concrete bug or production incident encountered and how you resolved it]

**Result.** Powers the live double opt-in newsletter signup on `https://talga.dev` with Cloudflare Turnstile bot protection, Redis-backed admin sessions, structured Bunyan tracing, and GitHub Actions CI. [ask: subscriber count, test count, or latency/cost number]

## The evidence
- Integration and property tests (`wiremock`, `quickcheck`, isolated SQLite DB per test)
- GitHub Actions CI workflow (`.github/workflows/`)
- Live deployment at https://talga.dev (`fly.toml` + `etc/litestream.yml`)
- What I'd do next: Add dedicated `/projects/` case-study routes and optimize cold-start latency on Fly.io
