*> RMELLIPT-U: numbers with an uncertainty for COBOL (the entries end in -U). Free format.
*> Call the C functions with the ending _propagate: COBOL passes arrays by reference.
*>   CALL STATIC "rm_elliptic_ellipk_propagate" USING BY REFERENCE RM-VALUE-U RM-STD-DEV-U
*>       RM-CORR-U RM-OUT-VALUE-U RM-OUT-STD-DEV-U RM-OUT-NOTE-U RM-OUT-GRAD-U
*>       BY REFERENCE RM-ERROR-DETAIL RETURNING WS-STATUS
*> RM-VALUE-U and RM-STD-DEV-U hold one measured number per input, in the order of the plain
*> function. RM-CORR-U is the n x n correlation matrix by rows (the identity here). After the call
*> read RM-OUT-NOTE-U: 0 nothing to report; else kind + 256 * (input position + 1); kind 1 is
*> near_limit (the result is valid), kind 2 is unavailable. CALL "rmc_note_text" USING
*> BY VALUE note BY REFERENCE RM-NOTE-TEXT-U BY VALUE 64 gives the text.
       01  RM-NOTE-KINDS-U.
           05  RM-NOTE-NEAR-LIMIT-U    BINARY-LONG VALUE 1.
           05  RM-NOTE-UNAVAILABLE-U   BINARY-LONG VALUE 2.
           05  RM-BAD-STD-DEV-U        BINARY-LONG VALUE 8.
           05  RM-BAD-CORRELATION-U    BINARY-LONG VALUE 9.
       01  RM-INPUT-U.
           05  RM-VALUE-U              COMP-2 OCCURS 4.
           05  RM-STD-DEV-U            COMP-2 OCCURS 4.
       01  RM-CORR-U.
           05  RM-CORR-ENTRY-U         COMP-2 OCCURS 16.
       01  RM-OUTPUT-U.
           05  RM-OUT-VALUE-U          COMP-2 OCCURS 3.
           05  RM-OUT-STD-DEV-U        COMP-2 OCCURS 3.
           05  RM-OUT-NOTE-U           BINARY-LONG OCCURS 3.
           05  RM-OUT-GRAD-U           COMP-2 OCCURS 12.
       01  RM-NOTE-TEXT-U              PIC X(64).
       01  RM-NOTE-KIND-U              BINARY-LONG.
