I will inspect the assigned base and existing wheel/gate workflow paths.
I will add licence staging and archive validation, then wire every wheel build and upload.
I will add focused workflow tests and run those plus the project gate where feasible.
This prevents release wheels from omitting the required licence texts.
Focused workflow and archive checks pass; gate checker rejects missing staging and validation. Next I run the project gate and review its result.
Gate stopped at lint standard: new Python lint findings include complexity, import order, and docstrings. I will fix those findings, rerun focused checks, then rerun the gate.
Fixed Python lint findings and Ruff now passes on both changed checker files. Focused workflow self-test still rejects all 22 mutations; rerunning gate now.
