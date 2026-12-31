# Language coverage

Each language of this library gives you the functions of the C header, with the names of its own style.
A few functions are not in every language. This page lists each of them with the reason, so that you
can see what to use instead. A language that is not in the table has all the functions.

| language | function | reason |
|---|---|---|
| excel-xll | `*_u` | The name is UNCERTAINTY: one worksheet function gives the uncertainty of any constant, so there is no function for each constant. |
| excel-xll | `measured` | The name is VALUE and UNCERTAINTY: a worksheet function gives one cell, and the pair has two numbers. |
| excel-xll | `measured_in` | The name is VALUE_IN and UNCERTAINTY: a worksheet function gives one cell, and the pair has two numbers. |
| excel-xll | `list` | A worksheet function of this add-in gives one cell and cannot give an array of indexes; use FIND with a name. |
| excel-xll | `search` | A worksheet function of this add-in gives one cell and cannot give an array of matches; the name is FIND. |
| excel-xll | `years` | A worksheet function of this add-in gives one cell and cannot give an array of years; the name is CODATA_YEAR. |
<<<<<<< HEAD
| wasm | `*_batch` | Use scalar calls for table rows; this binding exposes scalar results rather than caller-owned batch output buffers. |
| go | `*_batch` | Use scalar calls for table rows; this binding exposes scalar results rather than caller-owned batch output buffers. |
| ada | `*_batch` | Use scalar calls for table rows; this binding exposes scalar results rather than caller-owned batch output buffers. |
| r | `*_batch` | Use scalar calls for table rows; this binding exposes scalar results rather than caller-owned batch output buffers. |
| java | `*_batch` | Use scalar calls for table rows; this binding exposes scalar results rather than caller-owned batch output buffers. |
| csharp | `*_batch` | Use scalar calls for table rows; this binding exposes scalar results rather than caller-owned batch output buffers. |
| fortran | `*_batch` | Use scalar calls for table rows; this binding exposes scalar results rather than caller-owned batch output buffers. |
| cobol | `*_batch` | Use scalar calls for table rows; this binding exposes scalar results rather than caller-owned batch output buffers. |
| perl | `*_batch` | Use scalar calls for table rows; this binding exposes scalar results rather than caller-owned batch output buffers. |
| matlab | `*_batch` | Use scalar calls for table rows; this binding exposes scalar results rather than caller-owned batch output buffers. |
| excel | `*_batch` | Use scalar calls for table rows; this binding exposes scalar results rather than caller-owned batch output buffers. |
| excel-xll | `*_batch` | Use scalar calls for table rows; this binding exposes scalar results rather than caller-owned batch output buffers. |
=======
| wasm | `*_f32` | The forms of this language come with its own task. |
| python | `*_f32` | The forms of this language come with its own task. |
| go | `*_f32` | The forms of this language come with its own task. |
| ada | `*_f32` | The forms of this language come with its own task. |
| r | `*_f32` | The forms of this language come with its own task. |
| java | `*_f32` | The forms of this language come with its own task. |
| csharp | `*_f32` | The forms of this language come with its own task. |
| fortran | `*_f32` | The forms of this language come with its own task. |
| cobol | `*_f32` | The forms of this language come with its own task. |
| perl | `*_f32` | The forms of this language come with its own task. |
| matlab | `*_f32` | The forms of this language come with its own task. |
| excel | `*_f32` | The forms of this language come with its own task. |
| excel-xll | `*_f32` | The forms of this language come with its own task. |
>>>>>>> db88c729eab07e8d95550c59bc5d8214a28c18aa
