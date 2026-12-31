# Excel XLL

The native add-in calls the C library from 64-bit Excel for Windows.
See the [XLL guide](../docs/excel-xll.md) for installation and the function table.

`=QINFO.VERSION()` returns the version of the linked C library as cell text.
It takes no arguments and cannot fail. The C harness checks its registration,
zero-argument signature and text against `rm_qinfo_version()`.
