# Hexagonal GraphQL Task Platform (`todoapp_graphql`)

**Live:** https://github.com/abd0-omar/todoapp_graphql · **Code:** https://github.com/abd0-omar/todoapp_graphql · **Skills proven:** TypeScript, React, GraphQL, PostgreSQL, SQL, Redis, Rust, Testing, CI/CD

## The story
**Context.** Built a fullstack monorepo combining a Rust GraphQL backend (`Axum` + `async-graphql`) with a React/TypeScript Shadcn frontend to practice strict ports-and-adapters boundaries and schema-first SQL workflows.

**My role and constraints.** Solo author; designed clean separation between domain ports (`jwt_port`, `refresh_token_port`) and concrete infrastructure adapters (`jwt_jsonwebtoken`, `redis`) with type-safe database queries.

**Key decisions.**
1. **Hexagonal architecture (ports & adapters):** Isolated auth token signing and Redis refresh-token storage behind explicit workspace crates.
2. **Atlas + Refinery + Clorinde DAL workflow:** Defined declarative SQL in `schema.sql`, generated versioned migrations with Atlas, embedded them with Refinery at startup, and generated compile-time checked Rust queries with Clorinde.
3. **Elm-style React state (`kiss-for-react`):** Kept frontend mutations predictable via explicit state, actions, and reducers on top of Shadcn components.

**What went wrong.** [ask: concrete challenge faced during Atlas/Clorinde or GraphQL integration and how you solved it]

**Result.** Working monorepo with automated tests, GitHub Actions CI, HAProxy local dev proxy, and demo recording in README. [ask: add a deployed demo link or test count]

## The evidence
- Architecture and DAL workflow documented in README
- Automated tests and GitHub Actions CI
- Demo GIF in repository README
