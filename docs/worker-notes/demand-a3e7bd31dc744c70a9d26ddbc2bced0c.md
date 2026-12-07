# demand-a3e7bd31 worker notes
Fix ruff C901 in python/pyrmqinfo/_bind.py make() by splitting invoke into module helpers.
Then run gate.
- ruff C901 fixed by splitting make() into sizes/inputs/outputs/convert; also fixed TRY003/EM101/N818/S603/ISC004 lint-only (owner rule 3). Running gate.
