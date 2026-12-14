Plan: rewrite go/README.md in the new section layout, one section per function, generated from docs/pages/functions.md and the Go signatures.
Examples: new go/readme_examples_test.go (Go Example funcs with Output); a docs test checks that README blocks equal them.
Update TestDocsReadmeSections for the new headings.
