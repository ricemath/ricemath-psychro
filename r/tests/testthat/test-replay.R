# Replays the rows of the fixture table of the C library (the one that capi/tests/replay.c
# replays) through the R functions. The gate writes the table and sets RICEMATH_PSYCHRO_REPLAY.
# Row kinds: V (values), E (error code), I (round trip), U (SI result against IP result).

table_path <- Sys.getenv("RICEMATH_PSYCHRO_REPLAY")

fn <- function(name, unit, prec) {
  get(paste0(name, "_", unit, if (prec == "f32") "_f32" else ""), envir = asNamespace("ricemathpsychro"))
}

to_f32 <- function(x) readBin(writeBin(x, raw(), size = 4), "numeric", size = 4, n = length(x))

si_to_ip <- function(dim, v) {
  pound <- 0.45359237
  foot <- 0.3048
  inch <- 0.0254
  g0 <- 9.80665
  switch(dim,
    T = v * 9 / 5 + 32,
    P = v / (pound * g0 / (inch * inch)),
    V = v * pound / (foot^3),
    D = v * foot^3 / pound,
    v)
}

# Returns list(code, out): code 0 and the outputs, or the error code.
call_row <- function(f, args) {
  r <- tryCatch(do.call(f, as.list(unname(args))), ricemath_psychro_error = function(e) e)
  if (inherits(r, "ricemath_psychro_error")) list(code = r$code, out = numeric(0)) else list(code = 0L, out = as.numeric(r))
}

meets <- function(got, want, a, s, tol) {
  den <- a * abs(want) + s
  e <- if (den > 0) abs(got - want) / den else abs(got - want)
  !is.na(e) && e <= tol
}

check_row <- function(tok) {
  kind <- tok[1]
  name <- tok[3]
  unit <- tok[4]
  prec <- tok[5]
  f <- fn(name, unit, prec)
  n_in <- length(formals(f))
  num <- function(t) as.numeric(t)
  wantf <- if (prec == "f32") to_f32 else identity
  args <- num(tok[6:(5 + n_in)])
  rest <- tok[-(1:(5 + n_in))]
  res <- call_row(f, args)
  if (kind == "E") {
    return(res$code == as.integer(rest[1]))
  }
  tol <- num(rest[1])
  if (res$code != 0L) {
    return(FALSE)
  }
  outputs_ok <- function(res, rest, ff) {
    n <- as.integer(rest[1])
    ok <- TRUE
    for (i in seq_len(n)) {
      p <- rest[(2 + 4 * (i - 1)):(5 + 4 * (i - 1))]
      ok <- ok && meets(res$out[as.integer(p[1]) + 1L], wantf(num(p[2])), num(p[3]), num(p[4]), tol)
    }
    ok
  }
  if (kind == "V") {
    return(outputs_ok(res, rest[-1], f))
  }
  if (kind == "I") {
    via <- fn(rest[2], unit, prec)
    nv <- length(formals(via))
    vargs <- vapply(rest[3:(2 + nv)], function(t) {
      if (startsWith(t, "@")) res$out[as.integer(substring(t, 2)) + 1L] else num(t)
    }, numeric(1))
    back <- call_row(via, vargs)
    if (back$code != 0L) {
      return(FALSE)
    }
    tail <- rest[-(1:(2 + nv))]
    if (tail[1] == "R") {
      return(abs(res$out[1] * back$out[1] - 1) <= tol)
    }
    p <- tail[1:4]
    return(meets(back$out[as.integer(p[1]) + 1L], wantf(num(p[2])), num(p[3]), num(p[4]), tol))
  }
  # U: the IP inputs, then one dimension letter for each output
  fi <- fn(name, "ip", prec)
  ip <- call_row(fi, num(rest[2:(1 + n_in)]))
  dims <- strsplit(rest[2 + n_in], "")[[1]]
  if (ip$code != 0L || length(dims) != length(res$out)) {
    return(FALSE)
  }
  all(vapply(seq_along(dims), function(k) {
    c <- si_to_ip(dims[k], res$out[k])
    d <- abs(c - ip$out[k])
    err <- if (dims[k] == "T") d * 5 / 9 else if (c != 0) d / abs(c) else d
    !is.na(err) && err <= tol
  }, logical(1)))
}

test_that("every row of the fixture table gives the same result through R", {
  skip_if(table_path == "", "RICEMATH_PSYCHRO_REPLAY is not set")
  lines <- readLines(table_path)
  lines <- lines[nzchar(trimws(lines))]
  expect_gt(length(lines), 100)
  seen <- character()
  bad <- character()
  for (ln in lines) {
    tok <- strsplit(trimws(ln), "[[:space:]]+")[[1]]
    seen <- c(seen, paste(tok[3], tok[4], tok[5]))
    if (!isTRUE(check_row(tok))) bad <- c(bad, paste(tok[1:5], collapse = " "))
  }
  expect_identical(bad, character(0))
  # every function of the C library has at least one row
  exports <- getNamespaceExports("ricemathpsychro")
  fns <- setdiff(exports, "psychro_version")
  covered <- unique(vapply(strsplit(seen, " "), function(p) paste0(p[1], "_", p[2], if (p[3] == "f32") "_f32" else ""), ""))
  # psychro_bulk and psychro_bulk_merge are tested in test-bulk.R
  # the comfort and air process functions are replayed from their own reference rows (test-comfort.R)
  own <- "^(heat_index|wind_chill|humidex|mix_|sensible_heat|coil_|humidify_|bypass_factor|dry_air_mass_flow|psychro_bulk)"
  fns <- fns[!grepl(own, fns)]
  expect_identical(sort(setdiff(fns, covered)), character(0))
})
