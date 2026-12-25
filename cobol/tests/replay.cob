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
01 num-txt        pic x(120).
01 ten            usage comp-2 value 10.
01 num-sc         pic s9(5).
01 num-step       pic s9(5).
01 num-j          pic 9(5).
01 num-p          usage comp-2.
01 num-val        usage comp-2.
01 num-mant       pic x(120).
01 num-exp        pic x(20).
01 num-digits     pic x(120).
01 num-int        pic 9(17).
01 num-len        pic 9(4).
01 num-pt         pic 9(4).
01 num-k          pic 9(4).
01 num-n          pic 9(4).
01 num-e10        pic s9(5).
01 num-neg        pic x.
01 num-i          pic 9(4).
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

parse-num.
    *> Reads a decimal text (digits, '.', optional '-', optional e<exp>) into NUM-VAL as a double.
    *> It keeps 17 significant digits: more than a double holds.
    move spaces to num-mant num-exp num-digits
    move "n" to num-neg
    move 0 to num-e10
    unstring function trim(num-txt) delimited by "e" into num-mant num-exp
    if num-exp not = spaces
        move function numval(num-exp) to num-e10
    end-if
    if num-mant(1:1) = "-"
        move "y" to num-neg
        move num-mant(2:) to num-digits
        move num-digits to num-mant
    end-if
    move function length(function trim(num-mant)) to num-len
    move 0 to num-pt
    move 0 to num-n
    perform varying num-i from 1 by 1 until num-i > num-len
        if num-mant(num-i:1) = "."
            move num-i to num-pt
        else
            add 1 to num-n
            move num-mant(num-i:1) to num-digits(num-n:1)
        end-if
    end-perform
    if num-pt = 0
        compute num-pt = num-len + 1
    end-if
    move 1 to num-k
    perform until num-k > num-n or num-digits(num-k:1) not = "0"
        add 1 to num-k
    end-perform
    if num-k > num-n
        move 0 to num-val
    else
        compute num-i = num-n - num-k + 1
        if num-i > 17 move 17 to num-i end-if
        move function numval(num-digits(num-k:num-i)) to num-int
        compute num-e10 = num-e10 + (num-pt - 1) - (num-k - 1) - num-i
        *> The ** operator of GnuCOBOL is not exact for powers of 10. A power up to 10**22 is
        *> exact in a double, so the scale is applied in steps of at most 22.
        move num-int to num-val
        move num-e10 to num-sc
        perform until num-sc = 0
            if num-sc > 22
                move 22 to num-step
            else
                if num-sc < -22
                    move -22 to num-step
                else
                    move num-sc to num-step
                end-if
            end-if
            perform scale-step
            compute num-sc = num-sc - num-step
        end-perform
    end-if
    if num-neg = "y" compute num-val = 0 - num-val end-if.

scale-step.
    move 1 to num-p
    perform varying num-j from 1 by 1 until num-j > function abs(num-step)
        compute num-p = num-p * 10
    end-perform
    if num-step < 0
        compute num-val = num-val / num-p
    else
        compute num-val = num-val * num-p
    end-if.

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
    move spaces to fx-path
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
            move f3 to num-txt
            perform parse-num
            move num-val to want
            move f4 to num-txt
            perform parse-num
            move num-val to want2
            move 1.0e-15 to tol
            perform call-named
            add 1 to n-named
        end-if
    end-perform
    close fx.

call-named.
    *> Each named function is called by its C name, built from the fixture.
    perform call-named-plain
    perform check-status
    perform expect-close
    perform call-named-u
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
            move f5 to num-txt
            perform parse-num
            move num-val to want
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
    *> The two doubles each have a relative error below 1.2e-16: the tolerance follows.
    call "rm_constants_measured_in" using by value idx by value year-b
        by reference got2 by reference want2 by reference RM-CONSTANTS-DETAIL
        returning status-rc
    perform check-status
    add 1 to checks
    compute diff = function abs(got - want)
    if diff > 3.0e-16 * function abs(got2) / want2 + 1.0e-12 * function abs(want)
        add 1 to fails
        display "FAIL sigma " lbl " " year-b " " year-a " got " got " want " want
    end-if.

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
    *> `needed` counts the final 0 byte
    if txt(1:14) not = "speed_of_light" or needed not = 15
        add 1 to fails display "FAIL key text"
    end-if
    move "unit" to lbl
    call "rm_constants_unit" using by value idx by reference txt by value buflen
        by reference needed by reference RM-CONSTANTS-DETAIL returning status-rc
    perform check-status
    add 1 to checks
    if txt(1:5) not = "m s-1" or needed not = 6
        add 1 to fails display "FAIL unit text"
    end-if
    move "name" to lbl
    call "rm_constants_name" using by value idx by reference txt by value buflen
        by reference needed by reference RM-CONSTANTS-DETAIL returning status-rc
    perform check-status
    add 1 to checks
    if txt(1:24) not = "speed of light in vacuum"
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
    if got2 not = 0 or got not = 299792458 add 1 to fails display "FAIL measured" end-if.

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
    if needed not = 15 add 1 to fails display "FAIL needed " needed end-if.

expect-status-nonzero.
    add 1 to checks
    if status-rc = 0
        add 1 to fails
        display "FAIL " lbl " gave status 0"
    end-if.
copy RMNAMED.
end program replay.
