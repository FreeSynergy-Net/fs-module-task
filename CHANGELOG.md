# Changelog

Version = tag.

## 0.1.0

Working version, only lightly tested, may change.

- First version (written with AI help, Claude Sonnet 5.5): the Task kind as data. `commands.toml` is the sheet (fields, owned parts dependency, step and outcome, the natives set-progress, end, assign, unassign, respond, claim, release, claim-next, dependency.add/remove, step.add/set-done/remove), the catalog (`commands.json`) is generated from it at package time (module data mode: a sheet module has no Cargo, no crate and no committed generated file; `metainfo.xml` carries the version). The natives' code moves in from planning with T-1b. Nothing of the old task store is migrated (the project keeps no end-user task data).
- The task of a run (bound task): `task.create-for-run` (only the run itself, once per run) and the read word `task.steps` are in the sheet; the door-stamped `Context::run_mark()` that names the run's starter is not built yet (interfaces + rpc 0.15.0), so a bound task fails closed. Honest limit: `ai_access` (default no) and "due not before start" are not enforced yet (no sheet key and no predicate); the module must not be served before `ai_access` holds.
