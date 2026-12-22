# Checklist: fs-module-task

- [ ] T-1a: the Task kind as a sheet on the object layer with owned parts (TaskDependency, TaskStep, TaskOutcome) and its native words; first reviewed branch carries the CI callers.
- [ ] T-1b: move the kind code out of planning's tasks-core (its own store and the board duplicate are deleted, plan and Gantt stay in planning); the conformance families move with the kind.
- [ ] Facets listed directly (no Standard bundle; Mergeable absent); claim extends assign; ical and JSCalendar through fs-format-jscalendar.
- [ ] T-6: repeating tasks.
- [ ] Proof users: planning, board, the build workflow.
