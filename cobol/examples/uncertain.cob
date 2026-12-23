*> Plain calls use the existing copybook and arguments. Measured calls add -U.
identification division.
program-id. measured-example.
data division.
working-storage section.
copy RMPSYU.
procedure division.
main.
    move 25 to RM-INPUT-U(1)
    move 1 to RM-INPUT-U(2)
    move 0 to RM-STD-DEV-U(1)
    move 0.01 to RM-STD-DEV-U(2)
    perform VAP-PRES-FROM-REL-HUM-SI-U
    if RM-STATUS-U not = 0 or RM-NOTE-U(1) not = 513
        move 1 to return-code
        stop run
    end-if
    move 1 to RM-NOTE-INDEX-U
    perform NOTE-TEXT-U
    if RM-NOTE-TEXT-U(1:10) not = "near_limit"
        move 1 to return-code
        stop run
    end-if
    display "measured example: " RM-OUTPUT-U(1)
        " +/- " RM-OUTPUT-STD-U(1) " " RM-NOTE-TEXT-U(1:19)
    stop run.
copy RMPSYUC.
end program measured-example.
