# Concurrent Cinema Seat-Booking Backend (`cinema-booking-app`)

**Live:** https://github.com/abd0-omar/cinema-booking-app · **Code:** https://github.com/abd0-omar/cinema-booking-app · **Skills proven:** Rust, SQL, Redis, REST APIs, Security, Testing, CI/CD

## The story
**Context.** Built a Rust backend using the Gerust architecture to handle concurrent seat reservations safely without double-booking.

**My role and constraints.** Solo author; needed short-lived pessimistic seat locks across concurrent users while persisting confirmed bookings durably in SQLite and protecting mutating endpoints with asymmetric JWT auth.

**Key decisions.**
1. **Redis pessimistic holds + direct SQLite durable writes:** Used Redis for ephemeral seat holds/confirmations and persisted confirmed rows directly to SQLite without an unnecessary abstraction layer.
2. **Ed25519 JWT authentication via Trailbase sidecar:** Delegated signup/login and asymmetric JWT issuance to Trailbase and verified Bearer tokens / session cookies in Rust middleware.

**What went wrong.** [ask: race condition or auth edge case encountered and how you fixed it]

**Result.** Concurrent seat-booking service with integration tests, GitHub Actions CI, and demo recording in README. [ask: add deployed demo or concurrency test metric]

## The evidence
- Integration tests and GitHub Actions CI
- Demo GIF and auth architecture in repository README
