*> K(m) with a standard deviation, by the C call rm_elliptic_ellipk_propagate. The plain call
*> comes first (see pendulum.cob); this program adds the uncertainty and reads the note.
*> It ends with return code 1 when a check fails.
IDENTIFICATION DIVISION.
PROGRAM-ID. UNCERTAIN.

DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMELLIPT.
COPY RMELLIPT-U.
01  WS-STATUS               BINARY-LONG.
01  WS-SHOW                 PIC 9.9(6).
01  WS-FAILS                BINARY-LONG VALUE 0.

PROCEDURE DIVISION.
MAIN-PARA.
    *> m = 0.5 +/- 0.002: the note is 0 (nothing to report).
    MOVE 0.5 TO RM-VALUE-U(1)
    MOVE 0.002 TO RM-STD-DEV-U(1)
    MOVE 1.0 TO RM-CORR-ENTRY-U(1)
    INITIALIZE RM-ERROR-DETAIL
    CALL STATIC "rm_elliptic_ellipk_propagate" USING
        BY REFERENCE RM-VALUES-U RM-STD-DEVS-U RM-CORR-U
        RM-OUT-VALUES-U RM-OUT-STD-DEVS-U RM-OUT-NOTES-U RM-OUT-GRADS-U
        BY REFERENCE RM-ERROR-DETAIL
        RETURNING WS-STATUS
    END-CALL
    MOVE RM-OUT-VALUE-U(1) TO WS-SHOW
    DISPLAY "K(0.5) = " WS-SHOW
    MOVE RM-OUT-STD-DEV-U(1) TO WS-SHOW
    DISPLAY "std_dev = " WS-SHOW
    IF WS-STATUS NOT = 0 OR RM-OUT-NOTE-U(1) NOT = 0
        DISPLAY "FAILED: plain-range call"
        ADD 1 TO WS-FAILS
    END-IF
    *> m = 0.9995 +/- 0.001: m + 2 std_dev leaves the range, so the note is near_limit
    *> (kind 1 + 256 * input position 1); the status is still 0 and the result is valid.
    MOVE 0.9995 TO RM-VALUE-U(1)
    MOVE 0.001 TO RM-STD-DEV-U(1)
    CALL STATIC "rm_elliptic_ellipk_propagate" USING
        BY REFERENCE RM-VALUES-U RM-STD-DEVS-U RM-CORR-U
        RM-OUT-VALUES-U RM-OUT-STD-DEVS-U RM-OUT-NOTES-U RM-OUT-GRADS-U
        BY REFERENCE RM-ERROR-DETAIL
        RETURNING WS-STATUS
    END-CALL
    COMPUTE RM-NOTE-KIND-U = FUNCTION MOD(RM-OUT-NOTE-U(1), 256)
    IF WS-STATUS NOT = 0 OR RM-NOTE-KIND-U NOT = RM-NOTE-NEAR-LIMIT-U
        DISPLAY "FAILED: near_limit note"
        ADD 1 TO WS-FAILS
    END-IF
    CALL STATIC "rmc_note_text" USING
        BY VALUE RM-OUT-NOTE-U(1) BY REFERENCE RM-NOTE-TEXT-U BY VALUE 64
    END-CALL
    DISPLAY "note: " FUNCTION TRIM(RM-NOTE-TEXT-U)
    IF RM-NOTE-TEXT-U = SPACES
        DISPLAY "FAILED: note text"
        ADD 1 TO WS-FAILS
    END-IF
    IF WS-FAILS > 0
        MOVE 1 TO RETURN-CODE
    ELSE
        MOVE 0 TO RETURN-CODE
    END-IF
    STOP RUN.
