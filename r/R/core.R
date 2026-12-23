# Hand-written core: the call helper, the error class and the version.

.rm_call <- function(base, unit, prec, args, out_names, in_names) {
  x <- tryCatch(vapply(args, function(a) {
    if (inherits(a, "uncertain")) {
      stop(structure(list(message = "measured input", call = NULL),
                     class = c("ricemath_measured_input", "error", "condition")))
    }
    if (!is.numeric(a) || length(a) != 1L) {
      stop("each input must be one number", call. = FALSE)
    }
    as.double(a)
  }, numeric(1)), ricemath_measured_input = function(e) NULL)
  if (is.null(x)) return(.rm_uncertain(base, unit, prec, args, out_names, in_names))
  res <- .Call(rm_r_call, base, unit, prec, unname(x))
  if (is.integer(res)) {
    .rm_stop(res, in_names)
  }
  if (length(res) == 1L) res else stats::setNames(res, out_names)
}

# Code = kind + 256 * (input index + 1); code 5 is a null output pointer.
.rm_stop <- function(code, in_names, out_names = character()) {
  kind <- .Call(rm_r_error_kind_name, code)
  idx <- code %/% 256L
  input <- if (idx >= 1L && idx <= length(in_names)) in_names[[idx]] else NA_character_
  if (code %% 256L == 6L) input <- paste(input, "std_dev")
  if (code %% 256L == 8L && is.na(input)) input <- paste(out_names, collapse = ", ")
  msg <- if (is.na(input)) {
    sprintf("%s (code %d)", kind, code)
  } else {
    sprintf("input %s: %s (code %d)", input, kind, code)
  }
  stop(structure(class = c("ricemath_psychro_error", "error", "condition"),
                 list(message = msg, call = NULL, code = code, kind = kind, input = input)))
}

print.ricemath_psychro_error <- function(x, ...) {
  cat("<ricemath_psychro_error>", conditionMessage(x), "\n")
  invisible(x)
}

psychro_version <- function() .Call(rm_r_version)
