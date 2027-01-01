>>SOURCE FORMAT FREE
*> Stored-value checks of the _f32 forms: one call of each form, compared with the plain
*> function rounded one time, and the error path. Exit code 0 when all checks pass.
identification division.
program-id. forms.
data division.
working-storage section.
copy RMSTATUS.
copy RMDETAIL.
copy RMKEYS.
copy RMCHKDATA.
procedure division.
main.
    perform check-forms
    display "forms: " checks " checks, " fails " failures"
    if fails > 0
        move 1 to return-code
    end-if
    stop run.

copy RMFORMS.
copy RMCHKPROC.
