/* Batch calls preserve scalar bits and isolate invalid rows. */
#include "ricemath_elliptic.h"
#include <assert.h>
#include <math.h>
#include <string.h>

typedef int32_t (*scalar_call)(double, double *, rm_elliptic_error_detail *);
typedef int32_t (*batch_call)(const double *, size_t, double *, size_t, size_t *, rm_elliptic_error_detail *);

static void check_call(scalar_call scalar, batch_call batch) {
    const size_t lengths[] = {0, 1, 63, 64, 65, 200};
    double input[200], output[201];
    for (size_t row = 0; row < sizeof lengths / sizeof lengths[0]; ++row) {
        const size_t n = lengths[row];
        for (size_t i = 0; i < n; ++i) input[i] = (double)(i % 16) / 16.0;
        size_t first = 0;
        rm_elliptic_error_detail detail;
        assert(batch(input, n, output, n, &first, &detail) == 0);
        assert(first == SIZE_MAX && detail.code == 0);
        for (size_t i = 0; i < n; ++i) {
            double expected;
            assert(scalar(input[i], &expected, NULL) == 0);
            assert(memcmp(&expected, &output[i], sizeof expected) == 0);
        }
        const double bad[] = {NAN, INFINITY, 2.0};
        for (size_t j = 0; n > 0 && j < sizeof bad / sizeof bad[0]; ++j) {
            size_t index = n / 2;
            double saved = input[index], expected;
            rm_elliptic_error_detail scalar_detail;
            input[index] = bad[j];
            int32_t code = scalar(input[index], &expected, &scalar_detail);
            assert(batch(input, n, output, n, &first, &detail) == code);
            assert(first == index && isnan(output[index]));
            assert(strcmp(detail.field, scalar_detail.field) == 0);
            assert(strcmp(detail.reason, scalar_detail.reason) == 0);
            for (size_t i = 0; i < n; ++i) if (i != index) {
                assert(scalar(input[i], &expected, NULL) == 0);
                assert(memcmp(&expected, &output[i], sizeof expected) == 0);
            }
            input[index] = saved;
        }
        output[0] = -7.0;
        first = 42;
        assert(batch(input, n, output, n + 1, &first, &detail) != 0);
        assert(output[0] == -7.0 && first == 42);
        if (n) {
            assert(batch(input, n, output, n - 1, &first, NULL) != 0);
            assert(output[0] == -7.0 && first == 42);
        }
    }
    size_t first;
    rm_elliptic_error_detail detail;
    assert(batch(NULL, 0, NULL, 0, &first, NULL) == 0 && first == SIZE_MAX);
    assert(batch(NULL, 1, output, 1, &first, &detail) != 0);
    assert(batch(input, 1, NULL, 1, &first, &detail) != 0);
    assert(batch(input, 1, output, 1, NULL, &detail) != 0);
    input[0] = NAN; input[1] = 2.0; input[2] = 0.25;
    assert(batch(input, 3, output, 3, &first, &detail) != 0);
    assert(first == 0 && isnan(output[0]) && isnan(output[1]) && isfinite(output[2]));
}

int main(void) {
    check_call(rm_elliptic_ellipk, rm_elliptic_ellipk_batch);
    check_call(rm_elliptic_ellipe, rm_elliptic_ellipe_batch);
    check_call(rm_elliptic_nome, rm_elliptic_nome_batch);
    check_call(rm_elliptic_parameter_from_nome, rm_elliptic_parameter_from_nome_batch);
    return 0;
}
