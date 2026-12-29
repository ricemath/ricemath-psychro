I will inspect the task's base workflow files and repository instructions.
I will update only the authorized workflow and changelog files if the base matches the request.
I will verify the focused workflow prerequisites and changelog facts without running the long full gate.
The prerequisite test passed all 10 cases, including the updated image digest assertion.
The old digest search found no matches, and the release workflow has no diff from the base.
The full gate was not run because the task session budget explicitly forbids its 39-minute run; final review is complete.
