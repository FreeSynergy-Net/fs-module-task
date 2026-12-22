# Checklist: fs-module-task

- [ ] T-1a: the Task kind as a sheet on the object layer with owned parts (TaskDependency, TaskStep, TaskOutcome) and its native words; first reviewed branch carries the CI callers.
- [ ] T-1b: move the kind code out of planning's tasks-core (its own store and the board duplicate are deleted, plan and Gantt stay in planning); the conformance families move with the kind.
- [ ] Facets listed directly (no Standard bundle; Mergeable absent); claim extends assign; ical and JSCalendar through fs-format-jscalendar.
- [ ] T-6: repeating tasks.
- [ ] Proof users: planning, board, the build workflow.
- [ ] Kit run of the sheet through the host: word set before/after, clone rule, read-only progress/outcome, bound task refused for a person.
- [ ] German texts (`texts/de.mf2`): translation by a helper.
- [ ] Generic date rules (`day.rs`, `due.rs`) go to fs-types value objects; only task rules stay in the sheet.
- [ ] `target = "Actor"`, `"Profile"`, `"Run"` are names only until those kinds exist; check at the host.
- [ ] Until T-6, a JSCalendar import with a recurrence rule reports the loss or refuses; it never flattens.
- [ ] T-5 (delete the old crate in planning) only after the leak and claim families run green here.
- [ ] Rule predicates: "due not before start" and `percent` 0..100 as sheet rules need a field-comparison predicate in the host's spec vocabulary (card at fs-kernel-object-host); percent is read-only and range-checked by the `percent` param of task.set-progress meanwhile; the due/start order is NOT enforced yet.
- [ ] `ai_access` (kind word, default no): needs a sheet key; not enforced yet.
- [ ] Natives for dependencies and steps (task.dependency.add/remove, task.step.add/set-done/remove) carry the cycle, self-dependency and bound-task rules; kit rows: a cycle, a self-edge and a bound-step flip are refused on every path.
- [ ] Subtasks as parts of a parent (if wanted) are declared on the parent side; `parent` is a plain reference; a parent cycle is refused natively.
- [ ] Texts: help texts are named text objects (done); `de` file open.
- [ ] Before any release tag: the `ai_access` key (default no is a security floor; do not serve the module before it holds) and the due-not-before-start predicate.
- [ ] A run-bound task needs a way to set the read-only `run` at create (a native or a create param of the run's workflow).
