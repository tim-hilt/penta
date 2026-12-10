# Failing: TasksUITests.testADueDateAndTimeAreAddedAndCleared

Status: needs-triage

Fails on iPhone 15 Pro without any CLI change (checked on a stash of it):
`TasksUITests.swift:394: Failed to tap "task-due-add" Button: No matches found`.
Run: `make test-ui ONLY=pentaUITests/TasksUITests/testADueDateAndTimeAreAddedAndCleared`.
