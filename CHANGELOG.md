# Changelog

Version = tag.

## 0.2.0

Working version, only lightly tested, may change.

- Changed (breaking, written with AI help, Claude Sonnet 5.5): the module is named `tasks` (plural, like every module name): package `fs-module-tasks`, host name `tasks`, component id `net.freesynergy.tasks`. The kind and the contract stay `task`/`tasks` as they were. Consumers name the package `fs-module-tasks` in the same wave.
- Removed (breaking, in 0.y a minor): the public command keys `task.create`, `task.edit` and `task.delete` (the `old_keys` of the kind) are gone; a caller that still sends them is refused, the generic words (`tasks.create`, `tasks.update`, `tasks.delete`) are the only ones. Nothing in the project's repos calls the old keys any more.
- Added (written with AI help, Claude Sonnet 5.5): the kind `tasks` names its form with the new kind key `forms = ["tasks@1.0.0"]` (one form with every field), so the object host (0.4.6 or newer reads the key) knows the form. Showing tasks in a window still waits for the carrier of these entries to the starter (an interfaces word, a card of the interfaces owner). The Task fields are unchanged. The natives (claim, assign, end, steps, dependencies, bound tasks) now come in 0.3.0; the object host reads the `forms` key from 0.4.6.

## 0.1.1

Working version, only lightly tested, may change.

- Fixed: the release caller (`.github/workflows/release.yml`) now grants the rights the called workflow asks (`id-token`, `attestations`, `packages`), passes the signing secrets; the release run of 0.1.0 failed at startup because of it, so 0.1.0 was never released. Windows is built (`windows-targets: x86_64`), macOS is off. The Task kind itself is unchanged (written with AI help, Claude Sonnet 5.5).

## 0.1.0

Working version, only lightly tested, may change.

- First version (written with AI help, Claude Sonnet 5.5): the Task kind as data. `commands.toml` is the sheet (fields, owned parts dependency, step and outcome); the catalog (`commands.json`) is generated from it at package time (module data mode: no Cargo, no crate, no committed generated file; `metainfo.xml` carries the version).
- The sheet for the object host (proof slice): top-level `rights = "owner-only"` (the host refuses a sheet with no rights rule) and `host = ">= 0.4"` (package `Requires: fs-object-host >= 0.4`); the `budget` measure uses the dimension `time` (an amount of working time; `capacity` is no dimension of the registry, so the host did not start the sheet).
- **What is NOT there yet (honest limits):** no natives are declared (set-progress, end, assign, unassign, respond, claim, release, claim-next, dependency.add/remove, step.add/set-done/remove, create-for-run, steps): a task can be created, read, changed (title, description, priority, start, due, duration, budget, capacity, labels), trashed and deleted with the generic words only. So there are no bound tasks (a task of a run), no dependencies, no steps, no maintainer change (the `maintainer` field is read-only and empty, the model of CUT-task-actors-events: one maintainer, any person kind, no maintainer means anyone who sees the task may do it), no claim and no progress or outcome yet; the fields they would own (`run`, `dependencies`, `steps`, `parent`, `assignee`, `progress`, `percent`, `outcome`) are read-only. `create` and `update` are human_only (an AI seat touches no task, fail closed); every kind carries `ai_access = "no"` (the AI floor of the kind: an AI actor sees and writes no task; the host applies it on commands and page reads, tool 191acacb). They come back in 0.2.0 as an additive step after the native code (T-1b) and `Context::run_mark()`. Nothing of the old task store is migrated (the project keeps no end-user task data). **Visibility, plainly:** a task is seen by its OWNER and its MAINTAINER (`sees = { via = "maintainer" }`, the owner always sees); the maintainer cannot be set yet (no natives), so today every task is owner-only in practice (fail closed). The AI floor is `ai_access = "no"` on every kind (host 0.3.0 enforces it on reads and writes; the package needs host 0.3.0 or newer).