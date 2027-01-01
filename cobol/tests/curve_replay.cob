*> Replay curve.tsv through the COBOL CALL interface, including record layouts.
identification division.
program-id. curve-replay.
environment division.
input-output section.
file-control.
    select reference-file assign to dynamic ws-path
        organization is line sequential file status ws-file-status.
data division.
file section.
fd reference-file.
01 reference-line pic x(2000).
working-storage section.
copy RMELLIPT.
01 ws-path pic x(512).
01 ws-file-status pic xx.
01 ws-eof binary-char value 0.
01 ws-rows binary-long value 0.
01 ws-skipped binary-long value 0.
01 ws-fails binary-long value 0.
01 ws-status binary-long.
01 ws-flag binary-long.
01 ws-good binary-long.
01 ws-root binary-long.
01 ws-a binary-double.
01 ws-b binary-double.
01 ws-p binary-double unsigned.
01 ws-k binary-double unsigned.
01 ws-count binary-double unsigned.
01 ws-want-count binary-double unsigned.
01 ws-trace binary-double.
01 ws-n binary-double unsigned.
01 ws-len binary-double unsigned.
01 ws-i binary-long.
01 ws-saved-point.
    05 ws-saved-infinity binary-long.
    05 filler pic x(4).
    05 ws-saved-x binary-double unsigned.
    05 ws-saved-y binary-double unsigned.
01 ws-num pic s9(38) usage comp-3.
01 ws-want pic s9(38) usage comp-3.
01 ws-real comp-2.
01 ws-s comp-2.
01 ws-expected comp-2.
01 ws-tolerance comp-2 value 1.0E-12.
01 ws-kind pic x(20).
01 ws-fields.
    05 ws-field pic x(80) occurs 12 times.
01 ws-work.
    05 ws-word binary-double unsigned occurs 8192 times.
01 ws-ap.
    05 ws-ap-value binary-double occurs 120 times.
01 ws-bad.
    05 ws-bad-value binary-char unsigned occurs 120 times.
01 ws-coefficients.
    05 ws-coeff binary-double occurs 120 times.
01 ws-expected-coefficients.
    05 ws-expected-coeff binary-double occurs 120 times.
procedure division.
main.
    accept ws-path from command-line
    open input reference-file
    if ws-file-status not = '00'
        display 'Cannot open curve data: ' ws-file-status
        stop run returning 1
    end-if
    perform until ws-eof = 1
        read reference-file
            at end move 1 to ws-eof
            not at end perform row-test
        end-read
    end-perform
    close reference-file
    perform coefficient-test
    perform reject-test
    if ws-rows = 0 add 1 to ws-fails end-if
    display 'cobol curve replay: ' ws-rows ' rows, ' ws-fails ' failures'
    display 'count rows above 1009 skipped: ' ws-skipped
    if ws-fails > 0 stop run returning 1 end-if
    stop run.
row-test.
    if reference-line = spaces or reference-line(1:1) = '#'
        exit paragraph
    end-if
    initialize ws-fields
    unstring reference-line delimited by x'09'
        into ws-kind ws-field(1) ws-field(2) ws-field(3)
        ws-field(4) ws-field(5) ws-field(6) ws-field(7)
        ws-field(8) ws-field(9) ws-field(10) ws-field(11)
    end-unstring
    add 1 to ws-rows
    evaluate ws-kind
        when 'curve' perform invariant-test
        when 'count' perform count-test
        when 'mul' perform multiply-test
        when 'big' perform big-point-test
        when 'trace' perform trace-test
        when 'coef11a1'
            compute ws-i = function numval(ws-field(1))
            compute ws-expected-coeff(ws-i) = function numval(ws-field(2))
        when 'lseries' perform series-test
        when 'lvalue11a1' perform value-test
        when 'angle' perform angle-test
        when 'euler' perform euler-test
        when other
            add 1 to ws-fails
            display 'Unknown curve row: ' ws-kind
    end-evaluate.
check-status.
    if ws-status not = RM-OK
        add 1 to ws-fails
        display 'FAIL ' ws-kind ' status=' ws-status
    end-if.
check-real.
    if function abs(ws-real - ws-expected) >
        ws-tolerance * function max(1, function abs(ws-expected))
        add 1 to ws-fails
        display 'FAIL ' ws-kind ' real result'
    end-if.
read-curve.
    compute ws-a = function numval(ws-field(1))
    compute ws-b = function numval(ws-field(2)).
invariant-test.
    perform read-curve
    call static 'rm_elliptic_curve_discriminant' using
        by value ws-a ws-b by reference RM-I128 RM-ERROR-DETAIL
        returning ws-status
    end-call
    perform check-status
    compute ws-num = RM-I128-HI * 18446744073709551616 + RM-I128-LO
    compute ws-want = function numval(ws-field(3))
    if ws-num not = ws-want add 1 to ws-fails end-if
    call static 'rm_elliptic_curve_j_invariant_fraction' using
        by value ws-a ws-b by reference RM-FRACTION RM-ERROR-DETAIL
        returning ws-status
    end-call
    perform check-status
    compute ws-num = RM-NUM-HI * 18446744073709551616 + RM-NUM-LO
    compute ws-want = function numval(ws-field(4))
    if ws-num not = ws-want add 1 to ws-fails end-if
    compute ws-num = RM-DEN-HI * 18446744073709551616 + RM-DEN-LO
    compute ws-want = function numval(ws-field(5))
    if ws-num not = ws-want add 1 to ws-fails end-if
    call static 'rm_elliptic_curve_j_invariant' using
        by value ws-a ws-b by reference ws-real RM-ERROR-DETAIL
        returning ws-status
    end-call
    perform check-status
    compute ws-expected = function numval(ws-field(4)) /
        function numval(ws-field(5))
    perform check-real.
count-test.
    perform read-curve
    compute ws-p = function numval(ws-field(3))
    *> Small-prime replay bounds the test time; big rows exercise point records.
    if ws-p > 1009
        add 1 to ws-skipped
        exit paragraph
    end-if
    compute ws-want-count = function numval(ws-field(4))
    call static 'rm_elliptic_curve_is_prime' using by value ws-p
        returning ws-flag end-call
    if ws-flag not = 1 add 1 to ws-fails end-if
    call static 'rm_elliptic_curve_point_count_work_len' using
        by value ws-p returning ws-len end-call
    if ws-len > 8192
        add 1 to ws-fails
        exit paragraph
    end-if
    call static 'rm_elliptic_curve_point_count' using
        by value ws-a ws-b ws-p by reference ws-work
        by value ws-len by reference ws-count RM-ERROR-DETAIL
        returning ws-status end-call
    perform check-count
    call static 'rm_elliptic_curve_point_count_bsgs' using
        by value ws-a ws-b ws-p by reference ws-work
        by value ws-len by reference ws-count RM-ERROR-DETAIL
        returning ws-status end-call
    perform check-count
    call static 'rm_elliptic_curve_point_count_legendre' using
        by value ws-a ws-b ws-p by reference ws-count RM-ERROR-DETAIL
        returning ws-status end-call
    perform check-count.
check-count.
    perform check-status
    if ws-count not = ws-want-count add 1 to ws-fails end-if.
read-point.
    perform read-curve
    compute ws-p = function numval(ws-field(3))
    initialize RM-POINT RM-POINT-OTHER RM-POINT-RESULT
    compute RM-POINT-X = function numval(ws-field(4))
    compute RM-POINT-Y = function numval(ws-field(5)).
multiply-test.
    perform read-point
    compute ws-k = function numval(ws-field(6))
    call static 'rmc_curve_scalar_mul' using
        by value ws-a ws-b ws-p by reference RM-POINT
        by value ws-k by reference RM-POINT-RESULT RM-ERROR-DETAIL
        returning ws-status end-call
    perform check-status
    if ws-field(7) = 'inf'
        if RM-RESULT-INFINITY not = 1 add 1 to ws-fails end-if
    else
        if RM-RESULT-INFINITY not = 0 or
            RM-RESULT-X not = function numval(ws-field(7)) or
            RM-RESULT-Y not = function numval(ws-field(8))
            add 1 to ws-fails
        end-if
    end-if
    perform point-test.
big-point-test.
    perform read-point
    perform point-test.
point-test.
    call static 'rmc_curve_is_on_curve' using
        by value ws-a ws-b ws-p by reference RM-POINT
        ws-flag RM-ERROR-DETAIL returning ws-status end-call
    perform check-status
    if ws-flag not = 1 add 1 to ws-fails end-if
    call static 'rmc_curve_double' using
        by value ws-a ws-b ws-p by reference RM-POINT
        RM-POINT-RESULT RM-ERROR-DETAIL returning ws-status end-call
    perform check-status
    move RM-POINT-RESULT to ws-saved-point
    move RM-POINT to RM-POINT-OTHER
    call static 'rmc_curve_add' using
        by value ws-a ws-b ws-p by reference RM-POINT RM-POINT-OTHER
        RM-POINT-RESULT RM-ERROR-DETAIL returning ws-status end-call
    perform check-status
    if ws-saved-infinity not = RM-RESULT-INFINITY or
        ws-saved-x not = RM-RESULT-X or ws-saved-y not = RM-RESULT-Y
        add 1 to ws-fails
    end-if
    call static 'rmc_curve_neg' using
        by value ws-a ws-b ws-p by reference RM-POINT
        RM-POINT-OTHER RM-ERROR-DETAIL returning ws-status end-call
    perform check-status
    if RM-OTHER-X not = RM-POINT-X or
        function mod(RM-OTHER-Y + RM-POINT-Y, ws-p) not = 0
        add 1 to ws-fails
    end-if
    call static 'rmc_curve_add' using
        by value ws-a ws-b ws-p by reference RM-POINT RM-POINT-OTHER
        RM-POINT-RESULT RM-ERROR-DETAIL returning ws-status end-call
    perform check-status
    if RM-RESULT-INFINITY not = 1 add 1 to ws-fails end-if
    move RM-POINT-RESULT to RM-POINT-OTHER
    call static 'rmc_curve_add' using
        by value ws-a ws-b ws-p by reference RM-POINT RM-POINT-OTHER
        RM-POINT-RESULT RM-ERROR-DETAIL returning ws-status end-call
    perform check-status
    if RM-RESULT-INFINITY not = 0 or RM-RESULT-X not = RM-POINT-X or
        RM-RESULT-Y not = RM-POINT-Y add 1 to ws-fails end-if.
trace-test.
    compute ws-p = function numval(ws-field(2))
    compute ws-want = function numval(ws-field(3))
    compute ws-count = ws-p + 1 - ws-want
    call static 'rm_elliptic_frobenius_trace' using
        by value ws-p ws-count by reference ws-trace RM-ERROR-DETAIL
        returning ws-status end-call
    perform check-status
    if ws-trace not = ws-want add 1 to ws-fails end-if.
coefficient-test.
    move 120 to ws-n
    initialize ws-ap ws-bad
    perform varying ws-i from 1 by 1 until ws-i > 120
        move ws-i to ws-p
        call static 'rm_elliptic_curve_is_prime' using by value ws-p
            returning ws-flag end-call
        if ws-flag = 1 move ws-expected-coeff(ws-i) to ws-ap-value(ws-i)
        end-if
    end-perform
    move 1 to ws-bad-value(11)
    call static 'rm_elliptic_l_coefficients' using
        by reference ws-ap ws-bad by value ws-n
        by reference ws-coefficients by value ws-n
        by reference RM-ERROR-DETAIL returning ws-status end-call
    perform check-status
    perform varying ws-i from 1 by 1 until ws-i > 120
        if ws-coeff(ws-i) not = ws-expected-coeff(ws-i)
            add 1 to ws-fails
            display 'FAIL coefficient ' ws-i
        end-if
    end-perform.
series-test.
    perform coefficient-test
    compute ws-s = function numval(ws-field(1))
    compute ws-n = function numval(ws-field(2))
    call static 'rm_elliptic_l_series' using
        by reference ws-coefficients by value ws-n ws-s
        by reference RM-L-VALUE RM-ERROR-DETAIL
        returning ws-status end-call
    perform check-status
    move RM-L-SUM to ws-real
    compute ws-expected = function numval(ws-field(3))
    perform check-real
    if RM-L-TAIL-BOUND < 0 add 1 to ws-fails end-if.
value-test.
    compute ws-p = function numval(ws-field(1))
    compute ws-root = function numval(ws-field(2))
    compute ws-n = function numval(ws-field(3))
    call static 'rm_elliptic_l_value_at_1' using
        by reference ws-coefficients by value ws-n ws-p ws-root
        by reference RM-L-VALUE RM-ERROR-DETAIL
        returning ws-status end-call
    perform check-status
    move RM-L-SUM to ws-real
    compute ws-expected = function numval(ws-field(4))
    perform check-real
    if RM-L-TAIL-BOUND < 0 add 1 to ws-fails end-if.
angle-test.
    compute ws-trace = function numval(ws-field(1))
    compute ws-p = function numval(ws-field(2))
    call static 'rm_elliptic_sato_tate_angle' using
        by value ws-trace ws-p by reference ws-real RM-ERROR-DETAIL
        returning ws-status end-call
    perform check-status
    compute ws-expected = function numval(ws-field(3))
    perform check-real.
euler-test.
    compute ws-trace = function numval(ws-field(1))
    compute ws-p = function numval(ws-field(2))
    compute ws-good = function numval(ws-field(3))
    compute ws-s = function numval(ws-field(4))
    call static 'rm_elliptic_euler_factor' using
        by value ws-trace ws-p ws-good ws-s
        by reference ws-real RM-ERROR-DETAIL returning ws-status end-call
    perform check-status
    compute ws-expected = function numval(ws-field(5))
    perform check-real.
reject-test.
    move 0 to ws-p
    call static 'rm_elliptic_curve_is_prime' using by value ws-p
        returning ws-flag end-call
    if ws-flag not = 0 add 1 to ws-fails end-if
    move 0 to ws-a ws-b
    move 99 to RM-I128-HI RM-I128-LO
    call static 'rm_elliptic_curve_discriminant' using
        by value ws-a ws-b by reference RM-I128 RM-ERROR-DETAIL
        returning ws-status end-call
    if ws-status = 0 or RM-DETAIL-CODE not = ws-status or
        RM-I128-HI not = 99 or RM-I128-LO not = 99
        add 1 to ws-fails
    end-if
    call static 'rm_elliptic_curve_discriminant' using
        by value ws-a ws-b by reference omitted omitted
        returning ws-status end-call
    if function mod(ws-status, 256) not = RM-NULL-POINTER
        add 1 to ws-fails
    end-if.
