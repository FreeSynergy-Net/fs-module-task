# Changelog

Version = tag.

## 0.1.0

Working version, only lightly tested, may change.

- First version (written with AI help, Claude Sonnet 5.5): the Task kind as data. `commands.toml` is the sheet (fields, owned parts dependency, step and outcome); the catalog (`commands.json`) is generated from it at package time (module data mode: no Cargo, no crate, no committed generated file; `metainfo.xml` carries the version).
- **What is NOT there yet (honest limits):** no natives are declared (set-progress, end, assign, unassign, respond, claim, release, claim-next, dependency.add/remove, step.add/set-done/remove, create-for-run, steps): a task can be created, read, changed (title, description, priority, start, due, duration, budget, capacity, labels), trashed and deleted with the generic words only. So there are no bound tasks (a task of a run), no dependencies, no steps, no assignment, no claim and no progress or outcome yet; the fields they would own (`run`, `dependencies`, `steps`, `parent`, `assignee`, `progress`, `percent`, `outcome`) are read-only. `create` and `update` are human_only (an AI seat touches no task, fail closed); every kind carries `ai_access = "no"` (the AI floor of the kind: an AI actor sees and writes no task; the host applies it on commands and page reads, tool 191acacb). They come back in 0.2.0 as an additive step after the native code (T-1b) and `Context::run_mark()`. Nothing of the old task store is migrated (the project keeps no end-user task data).