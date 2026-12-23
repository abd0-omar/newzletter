# Exec Hub — Centralized Executive Analytics Platform (`exec-hub-showcase`)

**Live:** https://github.com/abd0-omar/exec-hub-showcase/blob/main/media/brag.mp4 · **Code:** https://github.com/abd0-omar/exec-hub-showcase · **Skills proven:** TypeScript, React, Next.js, CSS, Tailwind CSS, Ruby, Ruby on Rails, PostgreSQL, SQL, Redis, Docker, Jira, ETL / ELT, Security, Testing, System design

## The story
**Context.** Built during my Fullstack Engineer Internship at **eSpace Technologies** (July – September 2026) to replace slow, manual monthly Jira utilization reports with a centralized executive analytics cockpit (PSCS Command Center).

**My role and constraints.** Fullstack Engineer Intern owning end-to-end features across `exec_hub_backend` (Rails 8.1 API) and `exec-hub-frontend` (Next.js 16 App Router) alongside a 6-engineer team. Production code and operational records are proprietary to eSpace, so the public showcase publishes architecture diagrams, contribution docs, and a 20s launch video built on 100% fictional placeholder data.

**Key decisions.**
1. **Passwordless Google OAuth SSO + Next.js BFF sessions:** Enforced `@espace.com.eg` hosted-domain authentication and server-side whitelist validation with `HttpOnly`/`SameSite=Lax` BFF cookies while keeping Rails as the sole identity authority.
2. **Airbyte-to-PostgreSQL Scenic SQL views:** Isolated Airbyte-managed `jira_*` ingestion tables from Rails schema migrations and exposed normalized compliance and utilization views through a dedicated service layer.
3. **Cache-first PostgreSQL + Sidekiq/Redis + n8n AI Insights:** Decoupled monthly AI analysis into asynchronous background jobs with PostgreSQL caching instead of naive per-request LLM generation.

**What went wrong.** Remediated a vulnerable `mail` gem CVE in CI, resolved Ransack/Tailwind CSS compilation issues inside Dockerized ActiveAdmin, and migrated frontend linting from deprecated `next lint` to flat-config ESLint 9.

**Result.** Delivered automated utilization, timesheet compliance, ActiveAdmin RBAC operations, and cached AI insights dashboards for leadership; documented with architecture diagrams and a 20s 1080p walkthrough video.

## The evidence
- Architecture documentation: https://github.com/abd0-omar/exec-hub-showcase/blob/main/docs/architecture.md
- Detailed contributions log: https://github.com/abd0-omar/exec-hub-showcase/blob/main/docs/my-contributions.md
- 20s 1080p launch video & GIF walkthrough: https://github.com/abd0-omar/exec-hub-showcase/blob/main/media/brag.mp4
