*> Replays the f64 reference rows of tests/fixtures/values.tsv through the C library.
*> Real functions are called straight with CALL (scalars BY VALUE). Functions that take a
*> complex number by value go through the wrappers of cobol/shim/rm_cobol.c.
*> Usage: replay <path of values.tsv>. Exit status 0 when every row agrees.
IDENTIFICATION DIVISION.
PROGRAM-ID. REPLAY.

ENVIRONMENT DIVISION.
INPUT-OUTPUT SECTION.
FILE-CONTROL.
    SELECT FIXTURE-FILE ASSIGN TO DYNAMIC WS-PATH
        ORGANIZATION IS LINE SEQUENTIAL.

DATA DIVISION.
FILE SECTION.
FD  FIXTURE-FILE.
01  FIXTURE-LINE            PIC X(2000).

WORKING-STORAGE SECTION.
COPY RMELLIPT.

01  WS-PATH                 PIC X(512).
01  WS-EOF                  PIC X VALUE "N".
01  WS-ROWS                 BINARY-LONG VALUE 0.
01  WS-FAILS                BINARY-LONG VALUE 0.
01  WS-STATUS               BINARY-LONG.
01  WS-KIND                 BINARY-LONG.
01  WS-WITHIN              BINARY-LONG.
01  WANT-C.
    05  WANT-RE             COMP-2.
    05  WANT-IM             COMP-2.
01  WS-WANT-KIND            BINARY-LONG.
01  WS-NAME                 PIC X(40).
01  WS-TXT                  PIC X(80).
01  WS-BUF                  PIC X(82).
01  WS-NUM                  COMP-2.
01  WS-FAIL                 BINARY-LONG.
01  F-A                     PIC X(80).
01  F-AI                    PIC X(80).
01  F-B                     PIC X(80).
01  F-BI                    PIC X(80).
01  F-O                     PIC X(80).
01  F-OI                    PIC X(80).
01  F-SCALE                 PIC X(80).
01  F-K                     PIC X(80).
01  F-X                     PIC X(80).
01  F-ERR                   PIC X(80).
01  IN-A.
    05  IN-A-RE             COMP-2.
    05  IN-A-IM             COMP-2.
01  IN-B.
    05  IN-B-RE             COMP-2.
    05  IN-B-IM             COMP-2.
01  OUT-C.
    05  OUT-RE              COMP-2.
    05  OUT-IM              COMP-2.
01  WS-SCALE                COMP-2.
01  WS-K                    COMP-2.
01  WS-DIFF                 COMP-2.
01  WS-LIMIT                COMP-2.
01  WS-EPS                  COMP-2 VALUE 2.220446049250313E-16.
01  WS-ONE-OR-MORE          BINARY-LONG.
01  WS-BAD-M                COMP-2.

PROCEDURE DIVISION.
MAIN-PARA.
    ACCEPT WS-PATH FROM COMMAND-LINE
    OPEN INPUT FIXTURE-FILE
    PERFORM UNTIL WS-EOF = "Y"
        READ FIXTURE-FILE
            AT END MOVE "Y" TO WS-EOF
            NOT AT END PERFORM ROW-PARA
        END-READ
    END-PERFORM
    CLOSE FIXTURE-FILE
    PERFORM REJECT-PARA
    DISPLAY "cobol replay: " WS-ROWS " rows, " WS-FAILS " failures"
    IF WS-FAILS > 0
        MOVE 1 TO RETURN-CODE
    END-IF
    STOP RUN.

ROW-PARA.
    IF FIXTURE-LINE(1:1) = "#" OR FIXTURE-LINE(1:8) = "function"
        OR FIXTURE-LINE = SPACES
        EXIT PARAGRAPH
    END-IF
    MOVE SPACES TO WS-NAME F-A F-AI F-B F-BI F-O F-OI F-SCALE F-K F-X F-ERR
    UNSTRING FIXTURE-LINE DELIMITED BY X"09" INTO
        WS-NAME F-A F-AI F-B F-BI F-O F-OI F-SCALE F-K F-X F-ERR
    END-UNSTRING
    ADD 1 TO WS-ROWS
    MOVE F-A TO WS-TXT
    PERFORM PARSE-PARA
    MOVE WS-NUM TO IN-A-RE
    MOVE F-AI TO WS-TXT
    PERFORM PARSE-PARA
    MOVE WS-NUM TO IN-A-IM
    MOVE F-B TO WS-TXT
    PERFORM PARSE-PARA
    MOVE WS-NUM TO IN-B-RE
    MOVE F-BI TO WS-TXT
    PERFORM PARSE-PARA
    MOVE WS-NUM TO IN-B-IM
    MOVE F-O TO WS-TXT
    PERFORM PARSE-PARA
    MOVE WS-NUM TO WANT-RE
    MOVE F-OI TO WS-TXT
    PERFORM PARSE-PARA
    MOVE WS-NUM TO WANT-IM
    MOVE F-SCALE TO WS-TXT
    PERFORM PARSE-PARA
    MOVE WS-NUM TO WS-SCALE
    MOVE F-K TO WS-TXT
    PERFORM PARSE-PARA
    MOVE WS-NUM TO WS-K
    MOVE 0 TO OUT-RE OUT-IM
    INITIALIZE RM-ERROR-DETAIL
    PERFORM CALL-PARA
    PERFORM CHECK-PARA.

*> Read WS-TXT as a number with the C rules; "-" gives 0.
PARSE-PARA.
    MOVE 0 TO WS-NUM
    IF WS-TXT(1:1) = "-" AND WS-TXT(2:1) = SPACE
        EXIT PARAGRAPH
    END-IF
    MOVE SPACES TO WS-BUF
    STRING FUNCTION TRIM(WS-TXT) DELIMITED BY SIZE X"00" DELIMITED BY SIZE
        INTO WS-BUF
    END-STRING
    CALL STATIC "rmc_parse_double" USING
        BY REFERENCE WS-BUF
        BY REFERENCE WS-NUM
        RETURNING WS-STATUS
    END-CALL
    IF WS-STATUS NOT = 0
        DISPLAY "bad number in row of " FUNCTION TRIM(WS-NAME) ": " WS-TXT
        ADD 1 TO WS-FAILS
    END-IF.

CALL-PARA.
    MOVE -1 TO WS-STATUS
    EVALUATE FUNCTION TRIM(WS-NAME)
    WHEN "ellipk"
        CALL STATIC "rm_elliptic_ellipk" USING
            BY VALUE IN-A-RE BY REFERENCE OUT-RE BY REFERENCE RM-ERROR-DETAIL
            RETURNING WS-STATUS
        END-CALL
    WHEN "ellipe"
        CALL STATIC "rm_elliptic_ellipe" USING
            BY VALUE IN-A-RE BY REFERENCE OUT-RE BY REFERENCE RM-ERROR-DETAIL
            RETURNING WS-STATUS
        END-CALL
    WHEN "nome"
        CALL STATIC "rm_elliptic_nome" USING
            BY VALUE IN-A-RE BY REFERENCE OUT-RE BY REFERENCE RM-ERROR-DETAIL
            RETURNING WS-STATUS
        END-CALL
    WHEN "parameter_from_nome"
        CALL STATIC "rm_elliptic_parameter_from_nome" USING
            BY VALUE IN-A-RE BY REFERENCE OUT-RE BY REFERENCE RM-ERROR-DETAIL
            RETURNING WS-STATUS
        END-CALL
    WHEN "jacobi_sn"
        CALL STATIC "rm_elliptic_jacobi_sn" USING
            BY VALUE IN-A-RE BY VALUE IN-B-RE
            BY REFERENCE OUT-RE BY REFERENCE RM-ERROR-DETAIL
            RETURNING WS-STATUS
        END-CALL
    WHEN "jacobi_cn"
        CALL STATIC "rm_elliptic_jacobi_cn" USING
            BY VALUE IN-A-RE BY VALUE IN-B-RE
            BY REFERENCE OUT-RE BY REFERENCE RM-ERROR-DETAIL
            RETURNING WS-STATUS
        END-CALL
    WHEN "jacobi_dn"
        CALL STATIC "rm_elliptic_jacobi_dn" USING
            BY VALUE IN-A-RE BY VALUE IN-B-RE
            BY REFERENCE OUT-RE BY REFERENCE RM-ERROR-DETAIL
            RETURNING WS-STATUS
        END-CALL
    WHEN "jacobi_am"
        CALL STATIC "rm_elliptic_jacobi_am" USING
            BY VALUE IN-A-RE BY VALUE IN-B-RE
            BY REFERENCE OUT-RE BY REFERENCE RM-ERROR-DETAIL
            RETURNING WS-STATUS
        END-CALL
    WHEN "jacobi_sn_complex"
        CALL STATIC "rmc_jacobi_sn_complex" USING
            BY REFERENCE IN-A BY REFERENCE IN-B-RE
            BY REFERENCE OUT-C BY REFERENCE RM-ERROR-DETAIL
            RETURNING WS-STATUS
        END-CALL
    WHEN "jacobi_cn_complex"
        CALL STATIC "rmc_jacobi_cn_complex" USING
            BY REFERENCE IN-A BY REFERENCE IN-B-RE
            BY REFERENCE OUT-C BY REFERENCE RM-ERROR-DETAIL
            RETURNING WS-STATUS
        END-CALL
    WHEN "jacobi_dn_complex"
        CALL STATIC "rmc_jacobi_dn_complex" USING
            BY REFERENCE IN-A BY REFERENCE IN-B-RE
            BY REFERENCE OUT-C BY REFERENCE RM-ERROR-DETAIL
            RETURNING WS-STATUS
        END-CALL
    WHEN "theta1"
        CALL STATIC "rmc_theta1" USING
            BY REFERENCE IN-A BY REFERENCE IN-B
            BY REFERENCE OUT-C BY REFERENCE RM-ERROR-DETAIL
            RETURNING WS-STATUS
        END-CALL
    WHEN "theta2"
        CALL STATIC "rmc_theta2" USING
            BY REFERENCE IN-A BY REFERENCE IN-B
            BY REFERENCE OUT-C BY REFERENCE RM-ERROR-DETAIL
            RETURNING WS-STATUS
        END-CALL
    WHEN "theta3"
        CALL STATIC "rmc_theta3" USING
            BY REFERENCE IN-A BY REFERENCE IN-B
            BY REFERENCE OUT-C BY REFERENCE RM-ERROR-DETAIL
            RETURNING WS-STATUS
        END-CALL
    WHEN "theta4"
        CALL STATIC "rmc_theta4" USING
            BY REFERENCE IN-A BY REFERENCE IN-B
            BY REFERENCE OUT-C BY REFERENCE RM-ERROR-DETAIL
            RETURNING WS-STATUS
        END-CALL
    WHEN "dedekind_eta"
        CALL STATIC "rmc_dedekind_eta" USING
            BY REFERENCE IN-A BY REFERENCE OUT-C BY REFERENCE RM-ERROR-DETAIL
            RETURNING WS-STATUS
        END-CALL
    WHEN "eisenstein_e4"
        CALL STATIC "rmc_eisenstein_e4" USING
            BY REFERENCE IN-A BY REFERENCE OUT-C BY REFERENCE RM-ERROR-DETAIL
            RETURNING WS-STATUS
        END-CALL
    WHEN "eisenstein_e6"
        CALL STATIC "rmc_eisenstein_e6" USING
            BY REFERENCE IN-A BY REFERENCE OUT-C BY REFERENCE RM-ERROR-DETAIL
            RETURNING WS-STATUS
        END-CALL
    WHEN "modular_discriminant"
        CALL STATIC "rmc_modular_discriminant" USING
            BY REFERENCE IN-A BY REFERENCE OUT-C BY REFERENCE RM-ERROR-DETAIL
            RETURNING WS-STATUS
        END-CALL
    WHEN "klein_j"
        CALL STATIC "rmc_klein_j" USING
            BY REFERENCE IN-A BY REFERENCE OUT-C BY REFERENCE RM-ERROR-DETAIL
            RETURNING WS-STATUS
        END-CALL
    WHEN OTHER
        DISPLAY "no call for function " FUNCTION TRIM(WS-NAME)
    END-EVALUATE.

CHECK-PARA.
    MOVE 0 TO WS-FAIL
    IF F-ERR(1:1) = "-" AND F-ERR(2:1) = SPACE
        IF WS-STATUS NOT = 0
            MOVE 1 TO WS-FAIL
        ELSE
            CALL STATIC "rmc_within" USING
                BY REFERENCE OUT-C BY REFERENCE WANT-C BY REFERENCE WS-K
                BY REFERENCE WS-EPS BY REFERENCE WS-SCALE
                RETURNING WS-WITHIN
            END-CALL
            IF WS-WITHIN NOT = 1
                MOVE 1 TO WS-FAIL
            END-IF
        END-IF
    ELSE
        EVALUATE TRUE
        WHEN F-ERR(1:7) = "NoValue"
            MOVE RM-NO-VALUE TO WS-WANT-KIND
        WHEN F-ERR(1:12) = "InvalidInput"
            MOVE RM-INVALID-INPUT TO WS-WANT-KIND
        WHEN F-ERR(1:11) = "Unsupported"
            MOVE RM-UNSUPPORTED TO WS-WANT-KIND
        WHEN OTHER
            MOVE -1 TO WS-WANT-KIND
        END-EVALUATE
        COMPUTE WS-KIND = FUNCTION MOD(WS-STATUS, 256)
        IF WS-STATUS <= 0 OR WS-KIND NOT = WS-WANT-KIND
            MOVE 1 TO WS-FAIL
        END-IF
    END-IF
    IF WS-FAIL = 1
        ADD 1 TO WS-FAILS
        DISPLAY "FAIL " FUNCTION TRIM(WS-NAME) " a=" FUNCTION TRIM(F-A)
            " ai=" FUNCTION TRIM(F-AI) " b=" FUNCTION TRIM(F-B)
            " status=" WS-STATUS " got=" OUT-RE " " OUT-IM
            " want=" WANT-RE " " WANT-IM
    END-IF.

*> Input that the C library rejects gives a status; the program goes on.
REJECT-PARA.
    MOVE 2.0 TO WS-BAD-M
    INITIALIZE RM-ERROR-DETAIL
    CALL STATIC "rm_elliptic_ellipk" USING
        BY VALUE WS-BAD-M BY REFERENCE OUT-RE BY REFERENCE RM-ERROR-DETAIL
        RETURNING WS-STATUS
    END-CALL
    ADD 1 TO WS-ROWS
    INSPECT RM-DETAIL-FIELD REPLACING ALL X"00" BY SPACE
    IF WS-STATUS = 0 OR RM-DETAIL-CODE NOT = WS-STATUS
        OR RM-DETAIL-FIELD NOT = "m"
        ADD 1 TO WS-FAILS
        DISPLAY "FAIL reject m=2: status=" WS-STATUS
    END-IF
    *> A null out pointer gives null_pointer (kind 5); a null detail is allowed.
    CALL STATIC "rm_elliptic_ellipk" USING
        BY VALUE WS-BAD-M BY REFERENCE OMITTED BY REFERENCE OMITTED
        RETURNING WS-STATUS
    END-CALL
    ADD 1 TO WS-ROWS
    COMPUTE WS-KIND = FUNCTION MOD(WS-STATUS, 256)
    IF WS-KIND NOT = RM-NULL-POINTER
        ADD 1 TO WS-FAILS
        DISPLAY "FAIL null out: status=" WS-STATUS
    END-IF.
