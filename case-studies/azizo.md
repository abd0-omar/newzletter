# Reverse-Engineered Rust Display Control Crate (`azizo` / `azizo-core`)

**Live:** https://crates.io/crates/azizo-core · **Code:** https://github.com/abd0-omar/azizo · **Skills proven:** Rust, Git

## The story
**Context.** Reverse-engineered Windows ASUS Splendid display controls and packaged them as an ergonomic, open-source Rust crate (`azizo-core`) published on crates.io under Apache-2.0.

**My role and constraints.** Solo author; reverse-engineered vendor display control interfaces without official SDK documentation and exposed a safe, single-instance Rust API.

**Key decisions.**
1. **Type-safe display mode structs (`NormalMode`, `VividMode`, `ManualMode`, `EyeCareMode`):** Enforced valid hardware parameter bounds at construction time (`Result<_, ControllerError>`).
2. **Single-instance controller ownership:** Prevented conflicting concurrent hardware state writes by limiting `AsusController::new()` to one active instance.

**What went wrong.** [ask: hardware/reverse-engineering hurdle you hit and how you solved it]

**Result.** Published `azizo-core` on crates.io with Apache-2.0 license and demo recording. [ask: crate downloads or next steps such as adding unit tests and CI]

## The evidence
- Published package: https://crates.io/crates/azizo-core
- Source and demo: https://github.com/abd0-omar/azizo
