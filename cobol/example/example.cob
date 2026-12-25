>>SOURCE FORMAT FREE
*> The example of cobol/README.md.
identification division.
program-id. example.
data division.
working-storage section.
copy RMSTATUS.
copy RMDETAIL.
copy RMKEYS.
01 status-rc   usage binary-long.
01 c-value     usage comp-2.
01 c-sigma     usage comp-2.
01 key-len     usage binary-c-long unsigned.
01 idx         usage binary-long unsigned.
procedure division.
main.
    call "rm_constants_speed_of_light" using by reference c-value
        by reference RM-CONSTANTS-DETAIL returning status-rc
    display "speed of light: " c-value " m s-1 (status " status-rc ")"

    move 6 to key-len
    call "rm_constants_from_key" using by reference "planck" by value key-len
        by reference idx by reference RM-CONSTANTS-DETAIL returning status-rc
    call "rm_constants_measured" using by value idx by reference c-value
        by reference c-sigma by reference RM-CONSTANTS-DETAIL returning status-rc
    display "planck: " c-value " J s (status " status-rc ")"

    move 12345 to idx
    call "rm_constants_value" using by value idx by reference c-value
        by reference RM-CONSTANTS-DETAIL returning status-rc
    if status-rc not = RM-CONSTANTS-OK
        inspect RM-DETAIL-REASON replacing all x"00" by space
        display "error " status-rc ": " function trim(RM-DETAIL-REASON)
    end-if
    stop run.
