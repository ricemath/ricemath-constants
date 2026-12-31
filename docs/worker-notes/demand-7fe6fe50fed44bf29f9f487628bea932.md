Will fix the reported Python number-form generator duplication and test lint findings.
Will preserve the existing API and metadata-driven forms, using shared binding helpers.
Will run focused tests and the relevant lint commands; the full gate belongs to merge tests.
The generator repeats the same C float-output call for every named getter; added a regression test for shared code and retained public metadata, and replaced both list copies.
