Will add C smoke assertions for error-detail layout, flags, error texts, null detail, and clearing after success.
Will preserve existing checks and limit smoke.c additions to 40 lines.
Will try the requested temporary generator/header mutation, restore it, and run the declared gate.
Only smoke.c and this required worker record will remain changed; the launcher handles commits.
Added 32 smoke.c lines without changing existing checks; both precision suites now cover the requested detail errors and success clearing, with unconditional layout and flag checks in main. Focused release build is running.
