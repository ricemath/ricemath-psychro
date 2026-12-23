*> Invalid deviations must be rejected in both precisions without output writes.
identification division.
program-id. uncertain-contract.
data division.
working-storage section.
copy RMPSYU.
01 input-text pic x(8).
01 input-format pic x(4) value "%lf" & x"00".
01 parsed binary-long signed.
procedure division.
main.
    move 25 to RM-INPUT-U(1)
    move 123 to RM-OUTPUT-U(1)
    move "nan" & x"00" to input-text
    perform read-deviation
    perform SAT-VAP-PRES-SI-U
    perform check-error
    perform SAT-VAP-PRES-SI-F32-U
    perform check-error
    move "inf" & x"00" to input-text
    perform read-deviation
    perform SAT-VAP-PRES-SI-U
    perform check-error
    perform SAT-VAP-PRES-SI-F32-U
    perform check-error
    display "COBOL nonfinite deviations and output preservation: passed"
    stop run.
read-deviation.
    call static "sscanf"
        using by reference input-text input-format RM-STD-DEV-U(1)
        returning parsed end-call
    if parsed not = 1 move 1 to return-code stop run end-if.
check-error.
    if function mod(RM-STATUS-U, 256) not = 6
        or RM-OUTPUT-U(1) not = 123
        display "FAIL: invalid std_dev must leave output unchanged"
        move 1 to return-code stop run
    end-if.
copy RMPSYUC.
end program uncertain-contract.
