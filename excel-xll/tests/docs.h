/* Document check of the XLL harness: the guide must match the exported UDFs. */
#ifndef XLL_TESTS_DOCS_H
#define XLL_TESTS_DOCS_H

#include "xll_abi.h"

/* Return 1 when the guide at path matches the module, else 0 after a message. */
int xll_docs(HMODULE module, const char *path);

#endif
