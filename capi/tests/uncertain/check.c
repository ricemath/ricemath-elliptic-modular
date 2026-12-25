/* C99 check of the optional header: layout, two headers together, note_text. */
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_elliptic_uncertain.h"
#include "other_library.h"
#include "ricemath_elliptic_uncertain.h"

#define STATIC_CHECK(name, cond) typedef char name[(cond) ? 1 : -1]
STATIC_CHECK(m_size, sizeof(rm_measured) == 16);
STATIC_CHECK(m_v, offsetof(rm_measured, value) == 0);
STATIC_CHECK(m_s, offsetof(rm_measured, std_dev) == 8);
STATIC_CHECK(o_size, sizeof(rm_measured_out) == 24);
STATIC_CHECK(o_v, offsetof(rm_measured_out, value) == 0);
STATIC_CHECK(o_s, offsetof(rm_measured_out, std_dev) == 8);
STATIC_CHECK(o_n, offsetof(rm_measured_out, note) == 16);
STATIC_CHECK(f_size, sizeof(rm_measured_f32) == 8);
STATIC_CHECK(f_v, offsetof(rm_measured_f32, value) == 0);
STATIC_CHECK(f_s, offsetof(rm_measured_f32, std_dev) == 4);
STATIC_CHECK(fo_size, sizeof(rm_measured_out_f32) == 12);
STATIC_CHECK(fo_v, offsetof(rm_measured_out_f32, value) == 0);
STATIC_CHECK(fo_s, offsetof(rm_measured_out_f32, std_dev) == 4);
STATIC_CHECK(fo_n, offsetof(rm_measured_out_f32, note) == 8);

int main(void) {
  const char *a = rm_elliptic_note_text(0);
  const char *b = rm_elliptic_note_text(RM_ELLIPTIC_NOTE_NEAR_LIMIT + 256 * 3);
  const char *c = rm_elliptic_note_text(RM_ELLIPTIC_NOTE_UNAVAILABLE);
  const char *d = rm_elliptic_note_text(-12345);
  const char *e = rm_elliptic_note_text(99);
  if (!a || !b || !c || !d || !e) return 1;
  if (!strcmp(a, b) || !strcmp(a, c) || !strcmp(b, c)) return 2;
  if (!*d || !*e) return 3;
  return 0;
}
