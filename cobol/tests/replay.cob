>>SOURCE FORMAT FREE
*> Replays the fixtures of tests/data through the C library, and checks the error paths.
*> Usage: replay <tests/data directory>. Exit code 0 when all checks pass.
identification division.
program-id. replay.
environment division.
input-output section.
file-control.
    select fx assign to dynamic fx-path organization line sequential file status fx-st.
data division.
file section.
fd fx.
01 fx-rec pic x(400).
working-storage section.
copy RMSTATUS.
copy RMDETAIL.
copy RMKEYS.
01 fx-path        pic x(300).
01 fx-st          pic xx.
01 data-dir       pic x(250).
01 tab            pic x value x"09".
01 f1 pic x(80). 01 f2 pic x(80). 01 f3 pic x(80).
01 f4 pic x(80). 01 f5 pic x(120). 01 f6 pic x(120).
01 idx            usage binary-long unsigned.
01 year-a         usage binary-short unsigned.
01 year-b         usage binary-short unsigned.
01 year-n         pic 9(5).
01 key-len        usage binary-c-long unsigned.
01 status-rc      usage binary-long.
01 got            usage comp-2.
01 got2           usage comp-2.
01 want           usage comp-2.
01 want2          usage comp-2.
01 diff           usage comp-2.
01 tol            usage comp-2.
01 flag           usage binary-long.
01 cnt            usage binary-c-long unsigned.
01 needed         usage binary-c-long unsigned.
01 buflen         usage binary-c-long unsigned.
01 txt            pic x(100).
01 id-list.
   05 ids        usage binary-long unsigned occurs 300.
01 yr-list.
   05 yrs        usage binary-short unsigned occurs 8.
01 null-ptr       usage pointer value null.
01 checks         pic 9(6) value 0.
01 fails          pic 9(6) value 0.
01 lbl          pic x(60).
01 n-val          pic 9(6) value 0.
01 n-sig          pic 9(6) value 0.
01 n-named        pic 9(6) value 0.
01 eof-sw         pic x value "n".

procedure division.
main.
    accept data-dir from command-line
    perform replay-named
    perform replay-earlier
    perform check-texts
    perform check-lists
    perform check-errors
    display "checks " checks " failures " fails " named " n-named " values " n-val " sigmas " n-sig
    if fails > 0 or n-named not = 20 or n-val = 0 or n-sig = 0
        display "COBOL TESTS FAILED"
        move 1 to return-code
    else
        display "COBOL TESTS PASSED"
    end-if
    stop run.

find-key.
    *> in: f2 holds a key; out: idx
    move function length(function trim(f2)) to key-len
    call "rm_constants_from_key" using
        by reference f2 by value key-len
        by reference idx by reference RM-CONSTANTS-DETAIL
        returning status-rc
    perform check-status.

check-status.
    add 1 to checks
    if status-rc not = 0
        add 1 to fails
        display "FAIL status " status-rc " in " lbl
    end-if.

expect-close.
    *> got vs want, relative tolerance tol
    add 1 to checks
    compute diff = function abs(got - want)
    if diff > tol * function abs(want)
        add 1 to fails
        display "FAIL " lbl " got " got " want " want
    end-if.

open-fixture.
    string function trim(data-dir) "/" function trim(f6) delimited by size into fx-path
    open input fx
    if fx-st not = "00"
        display "cannot open " function trim(fx-path)
        move 1 to return-code
        stop run
    end-if
    read fx at end move "y" to eof-sw end-read.

replay-named.
    *> named_constants.tsv: function key expected uncertainty
    move "named_constants.tsv" to f6
    move "n" to eof-sw
    perform open-fixture
    perform until eof-sw = "y"
        read fx at end move "y" to eof-sw end-read
        if eof-sw not = "y"
            unstring fx-rec delimited by tab into f1 f2 f3 f4
            move f1 to lbl
            move function numval-f(f3) to want
            move function numval-f(f4) to want2
            move 1.0e-15 to tol
            perform call-named
            add 1 to n-named
        end-if
    end-perform
    close fx.

call-named.
    *> Each named function is called by its C name, built from the fixture.
    move spaces to txt
    string "rm_constants_" function trim(f1) delimited by size into txt
    call txt using by reference got by reference RM-CONSTANTS-DETAIL returning status-rc
    perform check-status
    perform expect-close
    move spaces to txt
    string "rm_constants_" function trim(f1) "_u" delimited by size into txt
    call txt using by reference got by reference got2 by reference RM-CONSTANTS-DETAIL
        returning status-rc
    perform check-status
    perform expect-close
    perform find-key
    call "rm_constants_value" using by value idx by reference got
        by reference RM-CONSTANTS-DETAIL returning status-rc
    perform check-status
    perform expect-close
    *> the uncertainty: absolute check, 0 stays 0
    add 1 to checks
    compute diff = function abs(got2 - want2)
    if diff > 1.0e-15 * function abs(want2)
        add 1 to fails
        display "FAIL uncertainty " lbl
    end-if.

replay-earlier.
    *> earlier_years.tsv: kind key year from_year expected uncertainty
    move "earlier_years.tsv" to f6
    move "n" to eof-sw
    perform open-fixture
    perform until eof-sw = "y"
        read fx at end move "y" to eof-sw end-read
        if eof-sw not = "y"
            unstring fx-rec delimited by tab into f1 f2 f3 f4 f5 f6
            move f2 to lbl
            move function numval(f3) to year-n
            move year-n to year-a
            move function numval(f4) to year-n
            move year-n to year-b
            move function numval-f(f5) to want
            perform find-key
            evaluate function trim(f1)
                when "value"
                    move 1.0e-15 to tol
                    perform call-value-in
                    add 1 to n-val
                when "sigma"
                    move 1.0e-9 to tol
                    perform call-sigma
                    add 1 to n-sig
            end-evaluate
        end-if
    end-perform
    close fx.

call-value-in.
    call "rm_constants_value_in" using by value idx by value year-a
        by reference got by reference RM-CONSTANTS-DETAIL returning status-rc
    perform check-status
    perform expect-close
    call "rm_constants_measured_in" using by value idx by value year-a
        by reference got by reference got2 by reference RM-CONSTANTS-DETAIL
        returning status-rc
    perform check-status
    perform expect-close.

call-sigma.
    call "rm_constants_change_in_sigma" using by value idx by value year-b
        by value year-a by reference got by reference RM-CONSTANTS-DETAIL
        returning status-rc
    perform check-status
    perform expect-close.

check-texts.
    move "speed_of_light" to f2
    perform find-key
    move "key" to lbl
    move 100 to buflen
    move spaces to txt
    call "rm_constants_key" using by value idx by reference txt by value buflen
        by reference needed by reference RM-CONSTANTS-DETAIL returning status-rc
    perform check-status
    add 1 to checks
    if txt(1:needed) not = "speed_of_light" or needed not = 14
        add 1 to fails display "FAIL key text"
    end-if
    move "unit" to lbl
    call "rm_constants_unit" using by value idx by reference txt by value buflen
        by reference needed by reference RM-CONSTANTS-DETAIL returning status-rc
    perform check-status
    add 1 to checks
    if txt(1:needed) not = "m s-1"
        add 1 to fails display "FAIL unit text"
    end-if
    move "name" to lbl
    call "rm_constants_name" using by value idx by reference txt by value buflen
        by reference needed by reference RM-CONSTANTS-DETAIL returning status-rc
    perform check-status
    add 1 to checks
    if txt(1:needed) not = "speed of light in vacuum"
        add 1 to fails display "FAIL name text"
    end-if
    move "is_exact" to lbl
    call "rm_constants_is_exact" using by value idx by reference flag
        by reference RM-CONSTANTS-DETAIL returning status-rc
    perform check-status
    add 1 to checks
    if flag not = 1 add 1 to fails display "FAIL is_exact" end-if
    move "find by symbol" to lbl
    move 1 to key-len
    call "rm_constants_find" using by reference "c" by value key-len
        by reference idx by reference RM-CONSTANTS-DETAIL returning status-rc
    perform check-status
    add 1 to checks
    if idx not = RM-C-SPEED-OF-LIGHT add 1 to fails display "FAIL find c" end-if
    move "relative_uncertainty" to lbl
    call "rm_constants_relative_uncertainty" using by value idx by reference got
        by reference RM-CONSTANTS-DETAIL returning status-rc
    perform check-status
    call "rm_constants_uncertainty" using by value idx by reference got
        by reference RM-CONSTANTS-DETAIL returning status-rc
    perform check-status
    call "rm_constants_measured" using by value idx by reference got by reference got2
        by reference RM-CONSTANTS-DETAIL returning status-rc
    perform check-status
    add 1 to checks
    if got not = 0 or got2 not = 299792458 add 1 to fails display "FAIL measured" end-if.

check-lists.
    move "list" to lbl
    move 300 to buflen
    call "rm_constants_list" using by reference id-list by value buflen
        by reference cnt by reference RM-CONSTANTS-DETAIL returning status-rc
    perform check-status
    add 1 to checks
    if cnt not = 226 or ids(1) not = 0 or ids(226) not = 225
        add 1 to fails display "FAIL list " cnt
    end-if
    move "search" to lbl
    move 14 to key-len
    call "rm_constants_search" using by reference "speed_of_light" by value key-len
        by reference id-list by value buflen by reference cnt
        by reference RM-CONSTANTS-DETAIL returning status-rc
    perform check-status
    add 1 to checks
    if cnt < 1 add 1 to fails display "FAIL search" end-if
    move "years" to lbl
    move 8 to buflen
    call "rm_constants_years" using by reference yr-list by value buflen
        by reference cnt by reference RM-CONSTANTS-DETAIL returning status-rc
    perform check-status
    add 1 to checks
    if cnt not = 3 or yrs(1) not = 2010 or yrs(3) not = 2022
        add 1 to fails display "FAIL years"
    end-if
    move "codata_year" to lbl
    call "rm_constants_codata_year" using by reference year-a
        by reference RM-CONSTANTS-DETAIL returning status-rc
    perform check-status
    add 1 to checks
    if year-a not = 2022 add 1 to fails display "FAIL codata_year" end-if.

expect-status.
    *> in: status-rc, n-val reused as nothing; want-rc in flag
    add 1 to checks
    if status-rc not = flag
        add 1 to fails
        display "FAIL " lbl " status " status-rc " want " flag
    end-if.

check-errors.
    *> A bad index gives a status, writes the detail and leaves the output alone.
    move "bad index" to lbl
    move 12345 to idx
    move 42 to got
    move low-values to RM-CONSTANTS-DETAIL
    call "rm_constants_value" using by value idx by reference got
        by reference RM-CONSTANTS-DETAIL returning status-rc
    move RM-CONSTANTS-INVALID-INPUT to flag
    perform expect-status
    add 1 to checks
    if got not = 42 or RM-DETAIL-KIND not = 1
        add 1 to fails display "FAIL detail of bad index"
    end-if
    move "bad year" to lbl
    move 1999 to year-a
    move 0 to idx
    call "rm_constants_value_in" using by value idx by value year-a
        by reference got by reference RM-CONSTANTS-DETAIL returning status-rc
    perform expect-status-nonzero
    move "no detail" to lbl
    call "rm_constants_value" using by value idx by reference got
        by value null-ptr returning status-rc
    move RM-CONSTANTS-OK to flag
    perform expect-status
    move 12345 to idx
    call "rm_constants_value" using by value idx by reference got
        by value null-ptr returning status-rc
    perform expect-status-nonzero
    move "null out" to lbl
    move 0 to idx
    call "rm_constants_value" using by value idx by value null-ptr
        by reference RM-CONSTANTS-DETAIL returning status-rc
    move RM-CONSTANTS-NULL-POINTER to flag
    perform expect-status
    move "unknown key" to lbl
    move 6 to key-len
    call "rm_constants_from_key" using by reference "nonono" by value key-len
        by reference idx by reference RM-CONSTANTS-DETAIL returning status-rc
    perform expect-status-nonzero
    move "short list" to lbl
    move 1 to buflen
    call "rm_constants_list" using by reference id-list by value buflen
        by reference cnt by reference RM-CONSTANTS-DETAIL returning status-rc
    move RM-CONSTANTS-LENGTH to flag
    perform expect-status
    add 1 to checks
    if cnt not = 226 add 1 to fails display "FAIL count on short list" end-if
    move "short text" to lbl
    move 0 to idx
    move 3 to buflen
    call "rm_constants_key" using by value idx by reference txt by value buflen
        by reference needed by reference RM-CONSTANTS-DETAIL returning status-rc
    move RM-CONSTANTS-LENGTH to flag
    perform expect-status
    add 1 to checks
    if needed not = 14 add 1 to fails display "FAIL needed " needed end-if.

expect-status-nonzero.
    add 1 to checks
    if status-rc = 0
        add 1 to fails
        display "FAIL " lbl " gave status 0"
    end-if.
end program replay.
