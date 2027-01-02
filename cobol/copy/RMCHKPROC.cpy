      *> Shared checks of the number-form tests. Each check counts one case; a failure prints
      *> the seed, the function, the inputs, both results and the line that repeats the run.
chk-rc.
    add 1 to checks
    if status-rc not = 0
        move "status is not zero" to why
        perform report-fail
    end-if.

chk-d1.
    move got-b to cmp-a
    move exp1-b to cmp-b
    perform cmp64.

chk-d2.
    move got2-b to cmp-a
    move exp2-b to cmp-b
    perform cmp64.

chk-dplain.
    add 1 to checks
    compute rel-diff = function abs(got-d - want-d)
    if rel-diff > NATIVE-REL-LIMIT * function abs(want-d)
        move got-b to cmp-a
        move want-b to cmp-b
        move "native form differs from plain" to why
        perform report-bits
    end-if.

chk-f1.
    move gotf-b to cmp-a
    move expf-b to cmp-b
    perform cmp32.

chk-fplain.
    move gotf-b to cmp-a
    move wantf-b to cmp-b
    perform cmp32.

chk-fplain2.
    move gotf2-b to cmp-a
    move wantf2-b to cmp-b
    perform cmp32.

cmp64.
    add 1 to checks
    if cmp-a not = cmp-b
        move "bits differ" to why
        move 16 to cmp-w
        perform report-bits
    end-if.

cmp32.
    add 1 to checks
    if cmp-a not = cmp-b
        move "bits differ" to why
        move 8 to cmp-w
        perform report-bits
    end-if.

report-bits.
    move cmp-a to hx-in
    perform to-hex
    move hx-out to hx-a
    move cmp-b to hx-in
    perform to-hex
    move hx-out to hx-b
    display "    results: got " hx-a " want " hx-b
    perform report-fail.

report-fail.
    add 1 to fails
    display "FAIL " function trim(why) " seed " function trim(seed-txt)
        " function " function trim(lbl)
    display "    inputs: " function trim(line-txt)
    display "repeat with RICEMATH_RANDOM_SEED=" function trim(seed-txt).

to-hex.
    *> hx-out = the 16 hex digits of hx-in
    move all "0" to hx-out
    move 16 to hx-k
    perform until hx-k = 0
        divide hx-in by 16 giving hx-q remainder hx-r
        if hx-r < 10
            move function char(hx-r + 49) to hx-out(hx-k:1)
        else
            move function char(hx-r + 88) to hx-out(hx-k:1)
        end-if
        move hx-q to hx-in
        subtract 1 from hx-k
    end-perform.

from-hex.
    *> hx-val = the value of the first hx-len hex digits of hx-src
    move 0 to hx-val
    perform varying hx-k from 1 by 1 until hx-k > hx-len
        compute hx-c = function ord(hx-src(hx-k:1))
        if hx-c < 59
            compute hx-val = hx-val * 16 + hx-c - 49
        else
            compute hx-val = hx-val * 16 + hx-c - 88
        end-if
    end-perform.
