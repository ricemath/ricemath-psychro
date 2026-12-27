# Hand-written bulk call with optional statistics. The statistics are calculated in the C
# library (rm_psychro_*_si_batch_stats); this file only builds the options and names the fields.

.rm_bulk_inputs <- list(
  moist_air_enthalpy = c("t_dry_bulb", "hum_ratio"),
  t_dry_bulb_from_enthalpy_and_hum_ratio = c("enthalpy", "hum_ratio"),
  moist_air_volume = c("t_dry_bulb", "hum_ratio", "pressure"),
  moist_air_density = c("t_dry_bulb", "hum_ratio", "pressure"),
  dry_air_density = c("t_dry_bulb", "pressure"),
  hum_ratio_from_vap_pres = c("vap_pres", "pressure")
)

.rm_bulk_options <- function(summary, limits, histogram, groups, n_groups) {
  ids <- NULL
  if (!is.null(groups)) {
    ids <- as.integer(groups)
    if (is.null(n_groups)) n_groups <- max(ids, -1L, na.rm = TRUE) + 1L
  } else {
    n_groups <- 0L
  }
  list(summary = isTRUE(summary),
       limits = if (is.null(limits)) NULL else as.double(limits),
       histogram = if (is.null(histogram)) NULL else as.double(histogram),
       n_groups = as.integer(n_groups),
       ids = ids)
}

# Bulk call of one of the six functions (SI units). With no option the call is a plain column
# call. The result has the named fields values, status and stats (stats is NULL when no
# statistic was asked for). A failed row has NaN, a status that is not zero and is left out of
# the statistics. groups: the group number (0, 1, ...) of each row of the whole file; with
# first_row the call reads the numbers from that row on. A call that the C library rejects raises ricemath_psychro_error.
psychro_bulk <- function(name, ..., summary = FALSE, limits = NULL, histogram = NULL,
                         groups = NULL, n_groups = NULL, first_row = 0, values = TRUE) {
  in_names <- .rm_bulk_inputs[[name]]
  if (is.null(in_names)) stop("no bulk call for this function", call. = FALSE)
  args <- list(...)
  if (length(args) != length(in_names)) {
    stop(sprintf("expected %d input vectors: %s", length(in_names),
                 paste(in_names, collapse = ", ")), call. = FALSE)
  }
  args <- lapply(args, as.double)
  opt <- .rm_bulk_options(summary, limits, histogram, groups, n_groups)
  res <- .Call(rm_r_bulk, name, unname(args), as.double(first_row), opt, opt$ids, isTRUE(values))
  if (res$code != 0L) .rm_stop(res$code, in_names)
  structure(list(values = res$values, status = res$status, stats = res$stats,
                 options = opt[c("summary", "limits", "histogram", "n_groups")]),
            class = "ricemath_psychro_bulk")
}

# Merge of two results made with the same statistics options (for example two threads or two
# chunks); either part may have no rows. The merge is done in the C library.
psychro_bulk_merge <- function(a, b) {
  if (!inherits(a, "ricemath_psychro_bulk") || !inherits(b, "ricemath_psychro_bulk") ||
      is.null(a$stats) || is.null(b$stats)) {
    stop("both parts must be bulk results with statistics", call. = FALSE)
  }
  res <- .Call(rm_r_bulk_merge, a$stats, b$stats, a$options)
  if (is.integer(res)) .rm_stop(res, character())
  structure(list(values = NULL, status = NULL, stats = res, options = a$options),
            class = "ricemath_psychro_bulk")
}
