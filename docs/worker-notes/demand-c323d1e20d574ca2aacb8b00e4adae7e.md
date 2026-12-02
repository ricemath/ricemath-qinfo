Will add C smoke assertions for error-detail layout, flags, error texts, null detail, and clearing after success.
Will preserve existing checks and limit smoke.c additions to 40 lines.
Will try the requested temporary generator/header mutation, restore it, and run the declared gate.
Only smoke.c and this required worker record will remain changed; the launcher handles commits.
