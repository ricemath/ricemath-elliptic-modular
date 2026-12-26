# Numbers with an uncertainty for the real-input functions. An object of the S3 class `uncertain`
# has a nominal value and a standard deviation (accessors `nominal()` and `std_dev()`, or the list
# elements of the same names). The package does not import the package of that class and needs no
# Imports entry: it knows only the class name and the accessors. The plain call runs first; this code
# runs only after the plain call failed because an argument is not a number.
# The value has the bits of the plain call. The result is value + sum(g[i] * (x[i] - nominal(x[i]))),
# made with the operators of the class, so all correlations between inputs stay.

.uncertain_scope <- c(
  "ellipk", "ellipe", "nome", "parameter_from_nome", "jacobi_sn", "jacobi_cn", "jacobi_dn",
  "jacobi_am", "jacobi_sn_cn_dn", "carlson_rf", "carlson_rd", "carlson_rc", "ellipf",
  "ellipe_incomplete", "carlson_rj", "carlson_rg", "ellippi", "ellippi_incomplete",
  "jacobi_sn_cn_dn_any_m", "jacobi_sn_any_m", "jacobi_cn_any_m", "jacobi_dn_any_m",
  "jacobi_arcsn", "jacobi_arccn", "jacobi_arcdn", "jacobi_epsilon", "jacobi_zeta"
)

.is_uncertain <- function(x) inherits(x, "uncertain")

.accessor <- function(field, x) {
  f <- get0(field, mode = "function")
  if (is.function(f)) f(x) else x[[field]]
}

.uncertain_condition <- function(kind, field, reason, extra = character()) {
  structure(
    class = c(paste0("elliptic_", kind), extra, "elliptic_error", "error", "condition"),
    list(message = paste0(kind, ": ", field, ": ", reason), call = NULL, kind = kind,
         field = field, reason = reason)
  )
}

.uncertain_correlation <- function(xs, sds) {
  n <- length(xs)
  corr <- diag(1, n)
  covariance <- get0("covariance", mode = "function")
  linked <- FALSE
  for (i in seq_len(n)) {
    for (j in seq_len(n)) {
      if (j <= i || !.is_uncertain(xs[[i]]) || !.is_uncertain(xs[[j]]) || sds[i] * sds[j] == 0) next
      r <- 0
      if (identical(xs[[i]], xs[[j]])) {
        r <- 1
      } else if (is.function(covariance)) {
        r <- max(-1, min(1, covariance(xs[[i]], xs[[j]]) / (sds[i] * sds[j])))
      }
      if (r != 0) {
        corr[i, j] <- r
        corr[j, i] <- r
        linked <- TRUE
      }
    }
  }
  if (linked) as.double(t(corr)) else NULL
}

.uncertain_output <- function(value, grad, xs) {
  result <- value
  for (i in seq_along(xs)) {
    if (.is_uncertain(xs[[i]]) && grad[i] != 0 && is.finite(grad[i])) {
      result <- result + grad[i] * (xs[[i]] - .accessor("nominal", xs[[i]]))
    }
  }
  result
}

.uncertain_call <- function(name, plain, args, error) {
  fnames <- names(formals(plain))
  bound <- tryCatch(as.list(match.call(plain, as.call(c(list(as.name(name)), args))))[-1],
                    error = function(e) NULL)
  if (is.null(bound) || length(bound) != length(fnames) || !all(fnames %in% names(bound))) stop(error)
  xs <- unname(bound[fnames])
  if (!any(vapply(xs, .is_uncertain, logical(1)))) stop(error)
  nominals <- vapply(xs, function(x) if (.is_uncertain(x)) as.double(.accessor("nominal", x)) else as.double(x),
                     numeric(1))
  sds <- vapply(xs, function(x) if (.is_uncertain(x)) as.double(.accessor("std_dev", x)) else 0, numeric(1))
  plain_result <- do.call(plain, as.list(nominals))
  out <- .check_uncertain(.Call(w_propagate, name, nominals, sds, .uncertain_correlation(xs, sds)))
  k <- length(out[[1]])
  grad <- matrix(out[[3]], nrow = k, byrow = TRUE)
  for (note in out[[2]]) {
    if (bitwAnd(note, 255L) == 1L && note >= 256L) {
      input <- fnames[bitwShiftR(note, 8L)]
      warning(structure(
        class = c("elliptic_near_limit", "near_limit", "warning", "condition"),
        list(message = paste0("near_limit: input ", input, ": nominal +/- 2 standard deviations leaves its range"),
             call = NULL, input = input)
      ))
    }
  }
  if (k == 1L) return(.uncertain_output(plain_result, grad[1, ], xs))
  fields <- c("sn", "cn", "dn")
  result <- list()
  unavailable <- list()
  for (j in seq_len(k)) {
    if (bitwAnd(out[[2]][j], 255L) == 2L || is.na(out[[1]][j])) {
      result[fields[j]] <- list(NA)
      unavailable[[fields[j]]] <- "jump: the value is not continuous within 2 std_dev of the inputs"
    } else {
      result[[fields[j]]] <- .uncertain_output(plain_result[[fields[j]]], grad[j, ], xs)
    }
  }
  result$unavailable <- unavailable
  structure(result, class = "elliptic_uncertain_result")
}

.check_uncertain <- function(result) {
  if (!inherits(result, "rm_elliptic_failure")) return(result)
  kinds <- c("8" = "bad_std_dev", "9" = "bad_correlation", "10" = "unavailable")
  kind <- kinds[as.character(bitwAnd(result$code, 255L))]
  if (is.na(kind)) .check(result)
  field <- if (nzchar(result$field)) result$field else "std_dev"
  stop(.uncertain_condition(unname(kind), field, result$reason))
}

print.elliptic_uncertain_result <- function(x, ...) {
  for (f in c("sn", "cn", "dn")) {
    cat(f, ": ", if (is.null(x[[f]]) || (length(x[[f]]) == 1L && is.na(x[[f]]))) "NA" else format(x[[f]]), "\n", sep = "")
  }
  if (length(x$unavailable)) {
    cat("unavailable:\n")
    for (f in names(x$unavailable)) cat("  ", f, ": ", x$unavailable[[f]], "\n", sep = "")
  }
  invisible(x)
}

.with_uncertain <- function(name, plain) {
  force(name)
  force(plain)
  function(...) {
    args <- list(...)
    tryCatch(
      plain(...),
      error = function(e) {
        if (inherits(e, "elliptic_error")) stop(e)
        .uncertain_call(name, plain, args, e)
      }
    )
  }
}

for (.name in .uncertain_scope) {
  assign(.name, .with_uncertain(.name, get(.name)))
}
rm(.name)
