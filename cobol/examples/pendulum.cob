*> The time of one swing of a 1 m pendulum that starts at 90 degrees, and sn, cn, dn at 0.5.
IDENTIFICATION DIVISION.
PROGRAM-ID. PENDULUM.

DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMELLIPT.
01  WS-M                    COMP-2.
01  WS-U                    COMP-2.
01  WS-K                    COMP-2.
01  WS-STATUS               BINARY-LONG.
01  WS-PERIOD               PIC 9V9(6).
01  WS-NUM                  PIC 9V9(6).
01  WS-SHOW                 PIC 9.9(6).
01  WS-SN-SHOW              PIC 9.9(6).
01  WS-CN-SHOW              PIC 9.9(6).
01  WS-DN-SHOW              PIC 9.9(6).

PROCEDURE DIVISION.
MAIN-PARA.
    *> m = sin(angle / 2) squared, with angle = pi / 2.
    MOVE 0.5 TO WS-M
    CALL STATIC "rm_elliptic_ellipk" USING
        BY VALUE WS-M BY REFERENCE WS-K BY REFERENCE RM-ERROR-DETAIL
        RETURNING WS-STATUS
    END-CALL
    IF WS-STATUS NOT = RM-OK
        DISPLAY "error code " WS-STATUS
        STOP RUN RETURNING 1
    END-IF
    COMPUTE WS-PERIOD ROUNDED = 4 * FUNCTION SQRT(1 / 9.81) * WS-K
    MOVE WS-PERIOD TO WS-SHOW
    DISPLAY WS-SHOW " s"

    MOVE 0.5 TO WS-U
    CALL STATIC "rm_elliptic_jacobi_sn_cn_dn" USING
        BY VALUE WS-U BY VALUE WS-M
        BY REFERENCE RM-SN-CN-DN BY REFERENCE RM-ERROR-DETAIL
        RETURNING WS-STATUS
    END-CALL
    IF WS-STATUS NOT = RM-OK
        DISPLAY "error code " WS-STATUS
        STOP RUN RETURNING 1
    END-IF
    COMPUTE WS-NUM ROUNDED = RM-SN
    MOVE WS-NUM TO WS-SN-SHOW
    COMPUTE WS-NUM ROUNDED = RM-CN
    MOVE WS-NUM TO WS-CN-SHOW
    COMPUTE WS-NUM ROUNDED = RM-DN
    MOVE WS-NUM TO WS-DN-SHOW
    DISPLAY "sn=" WS-SN-SHOW " cn=" WS-CN-SHOW " dn=" WS-DN-SHOW
    STOP RUN.
