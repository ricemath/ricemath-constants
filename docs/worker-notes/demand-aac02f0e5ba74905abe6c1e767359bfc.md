I will read the repository guidance and the four named gate scripts.
I will update only the missing-tool behavior and add the focused gate step.
I will check old-text references and run the focused step, not the full gate.
The first focused run exposed that a standalone source has no gate step() helper; I removed that display call.
The focused check now passes with the restricted PATH, and old-text searches return no matches.
I am reviewing the final diff and confirming only requested paths changed.
Final review confirms the four missing-tool guards, Swift comment-pattern correction, focused gate step and changelog are written.
The focused step passed; the full gate was not run because this task explicitly prohibits it.
