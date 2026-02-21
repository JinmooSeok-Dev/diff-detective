# diff-detective conventions

## Language
- Code & comments: English
- README, docs: Korean

## Formatting
- `cargo fmt` (rustfmt default)
- `cargo clippy -- -W clippy::all -D warnings` must pass

## Architecture
- Elm Architecture (TEA): Event → Action → Update → View
- `app.rs`: state + main loop
- `puzzle/`: content generation (extensible via ContentType)
- `game/`: scoring, difficulty, stats
- `ui/`: ratatui render functions

## Adding a new content type
1. Create `src/puzzle/content/<type>.rs` with `get_templates()` + `apply_<type>_mutations()`
2. Add variant to `ContentType` enum in `puzzle/mod.rs`
3. Add `DiffKind` variants if needed
4. Wire into `generator.rs` match
5. `ContentType::ALL` auto-updates menu

## Testing
- `cargo test` — all unit tests
- Tests live in `#[cfg(test)] mod tests` within each module
- Seed-based RNG (`StdRng::seed_from_u64`) for deterministic puzzle tests

## Pre-commit hook
`.git/hooks/pre-commit` runs: rustfmt check → clippy (tests are run in CI)

## Git
- Do not commit without explicit request
- Do not force push
