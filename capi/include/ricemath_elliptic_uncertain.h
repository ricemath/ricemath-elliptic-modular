/* Optional header: numbers with an uncertainty. The plain header does not change. */
#ifndef RICEMATH_ELLIPTIC_UNCERTAIN_H
#define RICEMATH_ELLIPTIC_UNCERTAIN_H
#include <stddef.h>
#include <stdint.h>
#include "ricemath_elliptic.h"
/*
 * The layout of the four types below is frozen. Each type is guarded, because
 * every ricemath library defines the same types: one value can go to two
 * libraries, and two headers in one program do not clash.
 * rm_measured is an input. rm_measured_out is an output. After each call, read note.
 * note: 0 nothing to report; otherwise kind + 256 * (input position + 1)
 * (zero-based input position plus one). Kind 1 near_limit: the result is
 * valid. Kind 2 unavailable: value and std_dev are NaN.
 */
#ifndef RM_MEASURED_DEFINED
#define RM_MEASURED_DEFINED
typedef struct { double value, std_dev; } rm_measured;
typedef struct { double value, std_dev; int32_t note; } rm_measured_out;
#endif
#ifndef RM_MEASURED_F32_DEFINED
#define RM_MEASURED_F32_DEFINED
typedef struct { float value, std_dev; } rm_measured_f32;
typedef struct { float value, std_dev; int32_t note; } rm_measured_out_f32;
#endif
#define RM_ELLIPTIC_NOTE_NEAR_LIMIT 1
#define RM_ELLIPTIC_NOTE_UNAVAILABLE 2
#ifdef __cplusplus
extern "C" {
#endif
const char *rm_elliptic_note_text(int32_t note);
#ifdef __cplusplus
}
#endif
#endif
