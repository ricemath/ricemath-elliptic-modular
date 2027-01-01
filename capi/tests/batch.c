/* Batch calls preserve scalar bits and isolate invalid rows. */
#include "ricemath_elliptic.h"
#include <assert.h>
#include <math.h>
#include <string.h>

typedef int32_t (*scalar_call)(double, double *, rm_elliptic_error_detail *);
typedef int32_t (*batch_call)(const double *, size_t, double *, size_t, size_t *, rm_elliptic_error_detail *);

static uint64_t bits(double value) {
    uint64_t result;
    _Static_assert(sizeof result == sizeof value, "double must have 64 bits");
    memcpy(&result, &value, sizeof result);
    return result;
}

static void check_scalar_bits(scalar_call scalar, const double *input,
                              const double *output, size_t n) {
    for (size_t i = 0; i < n; ++i) {
        double expected;
        assert(scalar(input[i], &expected, NULL) == 0);
        assert(bits(expected) == bits(output[i]));
    }
}

static void check_success(scalar_call scalar, batch_call batch,
                          const double *input, double *output, size_t n) {
    size_t first = 0;
    rm_elliptic_error_detail detail;
    assert(batch(input, n, output, n, &first, &detail) == 0);
    assert(first == SIZE_MAX);
    assert(detail.code == 0);
    check_scalar_bits(scalar, input, output, n);
}

static void check_bad_element(scalar_call scalar, batch_call batch,
                             double *input, double *output, size_t n, double bad) {
    const size_t index = n / 2;
    const double saved = input[index];
    double expected;
    size_t first = SIZE_MAX;
    rm_elliptic_error_detail detail;
    rm_elliptic_error_detail scalar_detail;
    input[index] = bad;
    const int32_t code = scalar(input[index], &expected, &scalar_detail);
    assert(code != 0);
    assert(batch(input, n, output, n, &first, &detail) == code);
    assert(first == index);
    assert(isnan(output[index]));
    assert(strcmp(detail.field, scalar_detail.field) == 0);
    assert(strcmp(detail.reason, scalar_detail.reason) == 0);
    check_scalar_bits(scalar, input, output, index);
    check_scalar_bits(scalar, input + index + 1, output + index + 1, n - index - 1);
    input[index] = saved;
}

static void check_lengths(batch_call batch, const double *input, double *output, size_t n) {
    size_t first = 42;
    rm_elliptic_error_detail detail;
    output[0] = -7.0;
    assert(batch(input, n, output, n + 1, &first, &detail) != 0);
    assert(output[0] == -7.0);
    assert(first == 42);
    if (n > 0) {
        assert(batch(input, n, output, n - 1, &first, NULL) != 0);
        assert(output[0] == -7.0);
        assert(first == 42);
    }
}

static void check_nulls(batch_call batch) {
    const double input[] = {0.25};
    double output[1];
    size_t first;
    rm_elliptic_error_detail detail;
    assert(batch(NULL, 0, NULL, 0, &first, NULL) == 0);
    assert(first == SIZE_MAX);
    assert(batch(NULL, 1, output, 1, &first, &detail) != 0);
    assert(batch(input, 1, NULL, 1, &first, &detail) != 0);
    assert(batch(input, 1, output, 1, NULL, &detail) != 0);
}

static void check_first_error(scalar_call scalar, batch_call batch) {
    const double input[] = {NAN, 2.0, 0.25};
    double output[3];
    double expected;
    size_t first;
    rm_elliptic_error_detail detail;
    assert(batch(input, 3, output, 3, &first, &detail) != 0);
    assert(first == 0);
    assert(isnan(output[0]));
    assert(isnan(output[1]));
    assert(scalar(input[2], &expected, NULL) == 0);
    assert(bits(output[2]) == bits(expected));
}

static void check_call(scalar_call scalar, batch_call batch) {
    const size_t lengths[] = {0, 1, 63, 64, 65, 200};
    const double bad[] = {NAN, INFINITY, 2.0};
    double input[200] = {0};
    double output[201];
    for (size_t row = 0; row < sizeof lengths / sizeof lengths[0]; ++row) {
        const size_t n = lengths[row];
        for (size_t i = 0; i < n; ++i) {
            input[i] = (double)(i % 16) / 16.0;
        }
        check_success(scalar, batch, input, output, n);
        if (n > 0) {
            for (size_t j = 0; j < sizeof bad / sizeof bad[0]; ++j) {
                check_bad_element(scalar, batch, input, output, n, bad[j]);
            }
        }
        check_lengths(batch, input, output, n);
    }
    check_nulls(batch);
    check_first_error(scalar, batch);
}

int main(void) {
    check_call(rm_elliptic_ellipk, rm_elliptic_ellipk_batch);
    check_call(rm_elliptic_ellipe, rm_elliptic_ellipe_batch);
    check_call(rm_elliptic_nome, rm_elliptic_nome_batch);
    check_call(rm_elliptic_parameter_from_nome, rm_elliptic_parameter_from_nome_batch);
    return 0;
}
