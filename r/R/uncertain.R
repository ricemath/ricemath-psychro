# Optional S3 uncertain inputs. No uncertainty package is imported.
.rm_accessor <- function(x, key) {
  if (is.list(x) && !is.null(x[[key]])) return(x[[key]])
  a <- attr(x, key, exact = TRUE)
  if (!is.null(a)) return(a)
  op <- utils::getS3method("Ops", "uncertain", optional = TRUE)
  env <- if (is.null(op)) .GlobalEnv else environment(op)
  accessor <- get0(key, envir = env, mode = "function", inherits = TRUE)
  if (is.null(accessor)) accessor <- get0(key, envir = .GlobalEnv, mode = "function")
  if (is.null(accessor)) stop(sprintf("uncertain input has no %s accessor", key), call. = FALSE)
  accessor(x)
}

.rm_uncertain <- function(base, unit, prec, args, out_names, in_names) {
  measured <- vapply(args, inherits, logical(1), "uncertain")
  number <- function(x, key) {
    v <- if (inherits(x, "uncertain")) .rm_accessor(x, key) else if (key == "nominal") x else 0
    if (!is.numeric(v) || length(v) != 1L) {
      stop(sprintf("%s must be one number", key), call. = FALSE)
    }
    as.double(v)
  }
  values <- vapply(args, number, numeric(1), "nominal")
  sd <- vapply(args, number, numeric(1), "std_dev")
  invalid <- which(!is.finite(sd) | sd < 0)
  if (length(invalid)) .rm_stop(as.integer(6 + 256 * invalid[1]), in_names, out_names)
  n <- length(args)
  corr <- diag(n)
  op <- utils::getS3method("Ops", "uncertain", optional = TRUE)
  env <- if (is.null(op)) .GlobalEnv else environment(op)
  covariance <- get0("covariance", envir = env, mode = "function", inherits = TRUE)
  if (is.null(covariance)) covariance <- get0("covariance", envir = .GlobalEnv, mode = "function")
  for (i in seq_len(n)) for (j in seq_len(n)) {
    if (i == j || !measured[i] || !measured[j] || !is.finite(sd[i]) ||
        !is.finite(sd[j]) || sd[i] <= 0 || sd[j] <= 0) next
    if (!is.null(covariance)) corr[i, j] <- covariance(args[[i]], args[[j]]) / (sd[i] * sd[j])
  }
  native <- .Call(rm_r_propagate, base, unit, prec, values, sd, as.double(t(corr)))
  if (is.integer(native)) .rm_stop(native, in_names, out_names)
  result <- vector("list", length(out_names))
  names(result) <- out_names
  unavailable <- list()
  for (k in seq_along(out_names)) {
    note <- native[[3]][k]
    if (note %% 256L == 2L) {
      result[[k]] <- NA
      unavailable[[out_names[k]]] <- "jump at a formula seam within 2 standard deviations"
      next
    }
    if (note %% 256L == 1L) {
      idx <- note %/% 256L
      input <- if (idx >= 1L && idx <= n) in_names[idx] else paste(in_names, collapse = ", ")
      warning(structure(list(message = paste("near_limit:", input, out_names[k]),
                             call = NULL, input = input),
                        class = c("ricemath_psychro_near_limit", "warning", "condition")))
    }
    delta <- 0
    for (i in which(measured)) {
      delta <- delta + native[[4]][(k - 1L) * n + i] * (args[[i]] - values[i])
    }
    value <- native[[1]][k]
    result[[k]] <- if (value == 0 && 1 / value < 0) -1 * (0 + -1 * delta) else value + delta
  }
  if (length(result) == 1L) return(result[[1]])
  result$unavailable <- unavailable
  structure(result, class = "ricemath_psychro_uncertain")
}

print.ricemath_psychro_uncertain <- function(x, ...) {
  print(unclass(x))
  invisible(x)
}
