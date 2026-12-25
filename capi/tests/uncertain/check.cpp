// C++ check: both headers in one program compile and link.
#include "ricemath_elliptic_uncertain.h"
#include "other_library.h"
int main() {
  rm_measured_out_f32 x = {1.0f, 0.5f, 0};
  const char *t = rm_elliptic_note_text(RM_ELLIPTIC_NOTE_UNAVAILABLE);
  return (t != nullptr && *t != 0 && x.note == 0 && sizeof(rm_measured_out) == 24) ? 0 : 1;
}
