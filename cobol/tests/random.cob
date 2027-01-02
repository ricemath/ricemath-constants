>>SOURCE FORMAT FREE
*> Random-input test. Reads the table that tools/random_check.py wrote (RICEMATH_RANDOM_TABLE),
*> calls each function of the table that this binding has, and compares (a) with the bits of
*> the Rust result in the table and (b) with the plain function (f32 forms: the plain result
*> rounded one time; native forms: relative NATIVE-REL-LIMIT).
*> Without the variable the program prints one line and passes. With RICEMATH_RANDOM_REQUIRED=1
*> a missing table or a table with no case for this binding is a failure.
identification division.
program-id. random.
environment division.
input-output section.
file-control.
    select tbl assign to dynamic tbl-path organization line sequential file status tbl-st.
data division.
file section.
fd tbl.
01 tbl-rec pic x(400).
working-storage section.
copy RMSTATUS.
copy RMDETAIL.
copy RMKEYS.
copy RMCHKDATA.
01 tbl-path  pic x(300) value spaces.
01 tbl-st    pic xx.
01 req-sw  pic x(8) value spaces.
01 eof-sw    pic x value "n".
01 fld-tab.
   05 fld    pic x(80) occurs 6.
01 res-txt   pic x(80).
01 p1        pic x(40).
01 p2        pic x(40).
01 hit       pic 9.
01 rows      pic 9(8) value 0.
01 covered   pic 9(8) value 0.
01 skipped   pic 9(8) value 0.
procedure division.
main.
    accept tbl-path from environment "RICEMATH_RANDOM_TABLE"
    accept req-sw from environment "RICEMATH_RANDOM_REQUIRED"
    if tbl-path = spaces
        if req-sw = "1"
            display "FAIL: RICEMATH_RANDOM_REQUIRED=1 and RICEMATH_RANDOM_TABLE is not set"
            move 1 to return-code
        else
            display "random check: RICEMATH_RANDOM_TABLE is not set, skipped"
        end-if
        stop run
    end-if
    open input tbl
    if tbl-st not = "00"
        display "FAIL: cannot open the table " function trim(tbl-path)
        move 1 to return-code
        stop run
    end-if
    perform until eof-sw = "y"
        read tbl at end move "y" to eof-sw end-read
        if eof-sw not = "y"
            perform do-line
        end-if
    end-perform
    close tbl
    compute covered = rows - skipped
    display "random check: seed " function trim(seed-txt) ", " covered " cases, "
        skipped " rows of other functions, " checks " checks, " fails " failures"
    if fails > 0
        move 1 to return-code
    else
        if covered = 0 and req-sw = "1"
            display "FAIL: the table has no case for this binding"
            move 1 to return-code
        end-if
    end-if
    stop run.

do-line.
    if tbl-rec(1:7) = "# seed "
        move tbl-rec(8:) to seed-txt
    else
        if tbl-rec not = spaces and tbl-rec(1:1) not = "#"
            add 1 to rows
            move tbl-rec to line-txt
            move spaces to fld-tab
            unstring tbl-rec delimited by x"09" into fld(1) fld(2) fld(3) fld(4) fld(5) fld(6)
            move fld(1) to lbl
            perform run-row
            if hit = 0
                add 1 to skipped
            end-if
        end-if
    end-if.

parse-res-d.
    move res-txt(3:16) to hx-src
    move 16 to hx-len
    perform from-hex
    move hx-val to exp1-b.

parse-res-f.
    move res-txt(3:8) to hx-src
    move 8 to hx-len
    perform from-hex
    move hx-val to expf-b.

parse-res-u.
    move spaces to p1 p2
    unstring res-txt(3:) delimited by "," into p1 p2
    move p1(3:16) to hx-src
    move 16 to hx-len
    perform from-hex
    move hx-val to exp1-b
    move p2(3:16) to hx-src
    perform from-hex
    move hx-val to exp2-b.

copy RMRANDOM.
copy RMCHKPROC.
