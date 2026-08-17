# [INIT]-[006] Документы и файлы агентов

**Статус:** сделано в инициализации 2026-08-17  
**Дата:** 2026-08-17

## Результат

Документы в стиле english-cards (версия 0.1, дата 17.08.2026). Источники правды: AGENTS → TECHSPEC → PRD → ROADMAP/BACKLOG → ADR → CHANGELOG. Skill домена и правила Cursor для агентов.

## DoD

- [x] Корневые md: `AGENTS.md`, `CLAUDE.md`, `README.md`, `PRD.md`, `TECHSPEC.md`, `BACKLOG.md`, `ROADMAP.md`, `TESTING.md`, `CHANGELOG.md`
- [x] ADR: rust vs C++, приложение не движок, workspace/crates
- [x] `docs/DECISION.md`, `docs/ANDROID.md`, `docs/PUZZLE-FORMAT.md`
- [x] `.cursor/rules/*.mdc`, `.cursor/skills/nonograms-domain/SKILL.md`
- [x] INIT-001…006 в BACKLOG отмечены `[x]`

## Изменённые файлы

- `AGENTS.md`, `CLAUDE.md`, `README.md`, `PRD.md`, `TECHSPEC.md`
- `BACKLOG.md`, `ROADMAP.md`, `TESTING.md`, `CHANGELOG.md`
- `ADR/001-rust-over-cpp.md`, `ADR/002-app-not-engine.md`, `ADR/003-workspace-and-crates.md`
- `docs/DECISION.md`, `docs/ANDROID.md`, `docs/PUZZLE-FORMAT.md`
- `.cursor/rules/*.mdc`
- `.cursor/skills/nonograms-domain/SKILL.md`
- `tasks/INIT-001.md` … `tasks/INIT-006.md`

## ADR

`ADR/001-rust-over-cpp.md` — стек v0; UI (Slint) и Android — следующие этапы.
