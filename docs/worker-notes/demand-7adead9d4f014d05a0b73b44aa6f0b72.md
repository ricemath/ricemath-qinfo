I will improve the existing Go user page using the repository's function descriptions and Go API.
I will retain useful installation, accuracy, and technical details and add a section for every function.
I will add executable documentation checks so displayed outputs come from Go calls.
I will run the focused Go tests and the declared project gate, without changing binding code.
The inherited page already covers all 54 calculations. I found missing accuracy maxima, incorrect release wording, stale install advice in docs/go.md, and an older link test that rejects section anchors; focused checks are running.
Focused tests exposed a second inherited failure: the example regex swallowed the import-only block and produced invalid Go. I constrained it to one fence and added a failing check for missing accuracy and corrected release facts.
All replay checks pass. Their measured maxima are 498203.9615535736 and 7.771063111152342 rounding units times scale, both from Bures distance; its near-equal-state subtraction explains the larger double-precision ratio. I also found malformed input rows and missing NoValue classifications for Haar and mutual information.
I repaired the argument tables, separate invalid-input from no-value causes, and explain both precisions in every section. The page now has Go-only release notes and measured accuracy; docs/go.md now uses checkout installation. I am adding signature and measured-accuracy regression checks before the gate.
The page checker passes. The full project gate is running; focused tests now cover exact signatures, all 56 example outputs, section anchors, and the two accuracy figures. I am checking lint output and the final documentation diff.
