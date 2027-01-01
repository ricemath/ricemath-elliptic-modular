*> RMELLIPT: status codes, constants and structs of
*> capi/include/ricemath_elliptic.h. Free format: compile with cobc -free.
*>
*> Status codes returned by each C function (BINARY-LONG).
       01  RM-STATUS-CODES.
           05  RM-OK                 BINARY-LONG VALUE 0.
           05  RM-INVALID-INPUT      BINARY-LONG VALUE 1.
           05  RM-UNSUPPORTED        BINARY-LONG VALUE 2.
           05  RM-NO-VALUE           BINARY-LONG VALUE 3.
           05  RM-NO-CONVERGENCE     BINARY-LONG VALUE 4.
           05  RM-NULL-POINTER       BINARY-LONG VALUE 5.
           05  RM-PANIC              BINARY-LONG VALUE 6.
           05  RM-UNKNOWN-ERROR      BINARY-LONG VALUE 7.
*> Bits of RM-DETAIL-SET.
       01  RM-DETAIL-BITS.
           05  RM-DETAIL-EXPECTED        BINARY-LONG VALUE 1.
           05  RM-DETAIL-FOUND           BINARY-LONG VALUE 2.
           05  RM-DETAIL-INDEX           BINARY-LONG VALUE 4.
           05  RM-DETAIL-EXPECTED-VALUE  BINARY-LONG VALUE 8.
           05  RM-DETAIL-FOUND-VALUE     BINARY-LONG VALUE 16.
*> rm_elliptic_error_detail (208 bytes, no padding).
       01  RM-ERROR-DETAIL.
           05  RM-DETAIL-CODE            BINARY-LONG.
           05  RM-DETAIL-SET             BINARY-LONG UNSIGNED.
           05  RM-DETAIL-EXPECTED-N      BINARY-DOUBLE UNSIGNED.
           05  RM-DETAIL-FOUND-N         BINARY-DOUBLE UNSIGNED.
           05  RM-DETAIL-INDEX-N         BINARY-DOUBLE UNSIGNED.
           05  RM-DETAIL-EXPECTED-VAL    COMP-2.
           05  RM-DETAIL-FOUND-VAL       COMP-2.
           05  RM-DETAIL-FIELD           PIC X(32).
           05  RM-DETAIL-REASON          PIC X(128).
*> rm_elliptic_complex (double) and rm_elliptic_complex_f32 (float).
       01  RM-COMPLEX.
           05  RM-RE                 COMP-2.
           05  RM-IM                 COMP-2.
       01  RM-COMPLEX-F32.
           05  RM-RE-F32             COMP-1.
           05  RM-IM-F32             COMP-1.
*> rm_elliptic_sn_cn_dn and rm_elliptic_sn_cn_dn_f32.
       01  RM-SN-CN-DN.
           05  RM-SN                 COMP-2.
           05  RM-CN                 COMP-2.
           05  RM-DN                 COMP-2.
       01  RM-SN-CN-DN-F32.
           05  RM-SN-F32             COMP-1.
           05  RM-CN-F32             COMP-1.
           05  RM-DN-F32             COMP-1.
*> rm_elliptic_sn_cn_dn_complex.
       01  RM-SN-CN-DN-COMPLEX.
           05  RM-CSN.
               10  RM-CSN-RE         COMP-2.
               10  RM-CSN-IM         COMP-2.
           05  RM-CCN.
               10  RM-CCN-RE         COMP-2.
               10  RM-CCN-IM         COMP-2.
           05  RM-CDN.
               10  RM-CDN-RE         COMP-2.
               10  RM-CDN-IM         COMP-2.
*> rm_elliptic_theta: four complex values.
       01  RM-THETA.
           05  RM-THETA-VALUE OCCURS 4 TIMES.
               10  RM-THETA-RE       COMP-2.
               10  RM-THETA-IM       COMP-2.
*> rm_elliptic_reduced (56 bytes).
       01  RM-REDUCED.
           05  RM-RED-TAU-RE         COMP-2.
           05  RM-RED-TAU-IM         COMP-2.
           05  RM-RED-A              BINARY-DOUBLE.
           05  RM-RED-B              BINARY-DOUBLE.
           05  RM-RED-C              BINARY-DOUBLE.
           05  RM-RED-D              BINARY-DOUBLE.
           05  RM-RED-ETA-ROOT       BINARY-CHAR UNSIGNED.
    05  FILLER                PIC X(7).

*> Exact signed 128-bit result: hi * 2^64 + lo (not a COBOL decimal).
       01  RM-I128.
           05  RM-I128-LO            BINARY-DOUBLE UNSIGNED.
           05  RM-I128-HI            BINARY-DOUBLE.
       01  RM-FRACTION.
           05  RM-NUM-LO             BINARY-DOUBLE UNSIGNED.
           05  RM-NUM-HI             BINARY-DOUBLE.
           05  RM-DEN-LO             BINARY-DOUBLE UNSIGNED.
           05  RM-DEN-HI             BINARY-DOUBLE.
*> rm_elliptic_point: 24 bytes on the supported 64-bit C ABI.
*> Explicit padding after the 32-bit infinity flag aligns x and y.
       01  RM-POINT.
           05  RM-POINT-INFINITY     BINARY-LONG.
           05  FILLER                PIC X(4).
           05  RM-POINT-X            BINARY-DOUBLE UNSIGNED.
           05  RM-POINT-Y            BINARY-DOUBLE UNSIGNED.
       01  RM-POINT-OTHER.
           05  RM-OTHER-INFINITY     BINARY-LONG.
           05  FILLER                PIC X(4).
           05  RM-OTHER-X            BINARY-DOUBLE UNSIGNED.
           05  RM-OTHER-Y            BINARY-DOUBLE UNSIGNED.
       01  RM-POINT-RESULT.
           05  RM-RESULT-INFINITY    BINARY-LONG.
           05  FILLER                PIC X(4).
           05  RM-RESULT-X           BINARY-DOUBLE UNSIGNED.
           05  RM-RESULT-Y           BINARY-DOUBLE UNSIGNED.
       01  RM-L-VALUE.
           05  RM-L-SUM              COMP-2.
           05  RM-L-TAIL-BOUND       COMP-2.
