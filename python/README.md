# pyrmqinfo

`pyrmqinfo` binds the C library of `ricemath-qinfo` with ctypes. Each platform wheel holds the
library in `pyrmqinfo/_lib/`; the package has no runtime dependency.

```sh
pip install pyrmqinfo
```

```python
import pyrmqinfo as q
```

See `docs/python.md` in the repository for the full guide.
