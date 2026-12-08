# pyrmathqinfo

`pyrmathqinfo` binds the C library of `ricemath-qinfo` with ctypes. Each platform wheel holds the
library in `pyrmathqinfo/_lib/`; the package has no runtime dependency.

```sh
pip install pyrmathqinfo
```

```python
import pyrmathqinfo as q
```

See `docs/python.md` in the repository for the full guide.
