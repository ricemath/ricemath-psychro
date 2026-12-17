*> Smoke test of the COBOL binding: a good call, a rejected call, the error text, the version.
*> Free format. Exit code 1 when a check fails.
IDENTIFICATION DIVISION.
PROGRAM-ID. SMOKE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMPSYST.
01  W-T COMP-2.
01  W-RH COMP-2.
01  W-P COMP-2.
01  W-OUT COMP-2 OCCURS 7 TIMES.
01  W-CODE PIC S9(9) COMP-5.
01  W-KIND PIC S9(9) COMP-5.
01  W-PTR USAGE POINTER.
01  W-STR PIC X(64) BASED.
01  W-N PIC S9(4) COMP-5.
01  W-FAILS PIC 9 VALUE 0.
PROCEDURE DIVISION.
MAIN.
    MOVE 25 TO W-T
    MOVE 0.5 TO W-RH
    MOVE 101325 TO W-P
    CALL "rm_psychro_calc_from_rel_hum_si"
        USING BY VALUE W-T BY VALUE W-RH BY VALUE W-P
              BY REFERENCE W-OUT (1) BY REFERENCE W-OUT (2)
              BY REFERENCE W-OUT (3) BY REFERENCE W-OUT (4)
              BY REFERENCE W-OUT (5) BY REFERENCE W-OUT (6)
              BY REFERENCE W-OUT (7)
        RETURNING W-CODE
    IF W-CODE NOT = RM-OK OR W-OUT (1) <= 0 OR W-OUT (1) >= 0.05
        DISPLAY "FAIL: a valid call must give status 0 and a humidity ratio"
        MOVE 1 TO W-FAILS
    END-IF
    MOVE -1 TO W-OUT (1)
    MOVE 2 TO W-RH
    CALL "rm_psychro_calc_from_rel_hum_si"
        USING BY VALUE W-T BY VALUE W-RH BY VALUE W-P
              BY REFERENCE W-OUT (1) BY REFERENCE W-OUT (2)
              BY REFERENCE W-OUT (3) BY REFERENCE W-OUT (4)
              BY REFERENCE W-OUT (5) BY REFERENCE W-OUT (6)
              BY REFERENCE W-OUT (7)
        RETURNING W-CODE
    IF W-CODE = RM-OK OR W-OUT (1) NOT = -1
        DISPLAY "FAIL: a relative humidity of 2 must give a status and write no output"
        MOVE 1 TO W-FAILS
    END-IF
    CALL "rm_psychro_error_kind" USING BY VALUE W-CODE RETURNING W-KIND
    IF W-KIND NOT = RM-KIND-OUT-OF-RANGE
        DISPLAY "FAIL: the kind of the status must be out_of_range"
        MOVE 1 TO W-FAILS
    END-IF
    CALL "rm_psychro_error_kind_name" USING BY VALUE W-KIND RETURNING W-PTR
    SET ADDRESS OF W-STR TO W-PTR
    MOVE 0 TO W-N
    INSPECT W-STR TALLYING W-N FOR CHARACTERS BEFORE INITIAL X"00"
    IF W-STR (1:W-N) NOT = "out_of_range"
        DISPLAY "FAIL: the kind name must be out_of_range"
        MOVE 1 TO W-FAILS
    END-IF
    CALL "rm_psychro_version" RETURNING W-PTR
    SET ADDRESS OF W-STR TO W-PTR
    MOVE 0 TO W-N
    INSPECT W-STR TALLYING W-N FOR CHARACTERS BEFORE INITIAL X"00"
    IF W-N = 0
        DISPLAY "FAIL: the version must not be empty"
        MOVE 1 TO W-FAILS
    END-IF
    IF W-FAILS = 0
        DISPLAY "smoke: ok, version " W-STR (1:W-N)
    ELSE
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.
END PROGRAM SMOKE.
