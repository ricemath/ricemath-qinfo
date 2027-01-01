# Language coverage

Each language package aims to give you the same functions as the C header. When a function is not in a
language, this page says why, in one row. If the table is empty, every language has every function that
it can have. A function that is not written yet is not in this table: it is in a short list that only gets shorter.

| language | function | reason |
| --- | --- | --- |

The C `_ratio` and `_i64` forms are checked with their plain function. Python selects
these input forms through its existing names; its generated form tests check coverage. The number forms of each
other language except JavaScript come with their own task; this exception applies only when its plain function exists.
JavaScript checks every form now; integer inputs use the same `Ratio` ending as ratio inputs.
