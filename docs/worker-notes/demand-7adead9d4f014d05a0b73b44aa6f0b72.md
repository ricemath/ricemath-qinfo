I will improve the existing Go user page using the repository's function descriptions and Go API.
I will retain useful installation, accuracy, and technical details and add a section for every function.
I will add executable documentation checks so displayed outputs come from Go calls.
I will run the focused Go tests and the declared project gate, without changing binding code.
The inherited page already covers all 54 calculations. I found missing accuracy maxima, incorrect release wording, stale install advice in docs/go.md, and an older link test that rejects section anchors; focused checks are running.
Focused tests exposed a second inherited failure: the example regex swallowed the import-only block and produced invalid Go. I constrained it to one fence and added a failing check for missing accuracy and corrected release facts.
