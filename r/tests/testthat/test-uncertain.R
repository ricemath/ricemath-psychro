# Caller-owned linear S3 class. Each coefficient names an independent source.
source_id <- 0L
measured <- function(nominal, std_dev, slopes = NULL) {
  if (is.null(slopes)) {
    source_id <<- source_id + 1L
    slopes <- stats::setNames(std_dev, as.character(source_id))
  }
  structure(list(nominal = nominal, std_dev = std_dev, slopes = slopes), class = "uncertain")
}
Ops.uncertain <- function(e1, e2) {
  if (!inherits(e1, "uncertain")) e1 <- measured(e1, 0, numeric())
  if (!inherits(e2, "uncertain")) e2 <- measured(e2, 0, numeric())
  if (.Generic == "*") {
    if (!length(e2$slopes)) {
      return(measured(e1$nominal * e2$nominal, e1$std_dev * abs(e2$nominal), e1$slopes * e2$nominal))
    }
    return(measured(e1$nominal * e2$nominal, e2$std_dev * abs(e1$nominal), e2$slopes * e1$nominal))
  }
  sign <- if (.Generic == "-") -1 else 1
  keys <- union(names(e1$slopes), names(e2$slopes))
  a <- e1$slopes[keys]; a[is.na(a)] <- 0
  b <- e2$slopes[keys]; b[is.na(b)] <- 0
  slopes <- stats::setNames(a + sign * b, keys)
  measured(e1$nominal + sign * e2$nominal, sqrt(sum(slopes^2)), slopes)
}
covariance <- function(x, y) {
  keys <- intersect(names(x$slopes), names(y$slopes))
  sum(x$slopes[keys] * y$slopes[keys])
}
registerS3method("Ops", "uncertain", Ops.uncertain)

reference_path <- Sys.getenv("RICEMATH_PSYCHRO_UNCERTAIN_REFERENCE",
                            file.path("..", "..", "..", "tests", "data", "uncertain_reference.tsv"))

test_that("Given reference inputs, When measured calls run, Then bits and gradients agree", {
  rows <- read.delim(reference_path, comment.char = "#", header = FALSE, stringsAsFactors = FALSE)
  for (k in seq_len(nrow(rows))) {
    row <- rows[k, ]
    f <- get(paste0(row[[2]], "_", row[[1]]), envir = asNamespace("ricemathpsychro"))
    values <- as.double(strsplit(row[[4]], ",", fixed = TRUE)[[1]])
    gradient <- as.double(strsplit(row[[5]], ",", fixed = TRUE)[[1]])
    args <- lapply(values, measured, std_dev = 1e-6)
    plain <- do.call(f, as.list(values))
    result <- do.call(f, args)
    if (!inherits(result, "uncertain")) {
      result <- result[[row[[3]]]]
      plain <- plain[[row[[3]]]]
    }
    expect_s3_class(result, "uncertain")
    expect_identical(writeBin(result$nominal, raw()), writeBin(plain, raw()))
    expect_equal(result$std_dev, sqrt(sum(gradient^2)) * 1e-6, tolerance = 1e-9)
    for (i in seq_along(args)) {
      expect_equal(unname(result$slopes[names(args[[i]]$slopes)]) / 1e-6,
                   gradient[i], tolerance = 1e-9)
    }
  }
})

test_that("Given one shared source, When results are subtracted, Then derivatives combine", {
  x <- measured(25, 0.1)
  a <- dry_air_enthalpy_si(x)
  b <- t_kelvin_from_t_celsius_si(x)
  expect_equal((a - b)$std_dev, 1005 * 0.1)
  expect_equal((a - a)$std_dev, 0)
  expect_equal(dry_air_enthalpy_si(measured(25, 0))$std_dev, 0)
  expect_type(dry_air_enthalpy_si(25), "double")
  expect_identical(a$nominal, dry_air_enthalpy_si(25))
  expect_identical(dry_air_enthalpy_si_f32(x)$nominal, dry_air_enthalpy_si_f32(25))
})

test_that("Given bad inputs and limits, When called, Then errors and warnings name inputs", {
  for (sd in c(-1, -1e-50, Inf, NaN)) {
    expect_error(sat_vap_pres_si(measured(25, sd)), "std_dev", class = "ricemath_psychro_error")
    expect_error(sat_vap_pres_si_f32(measured(25, sd)), "std_dev", class = "ricemath_psychro_error")
  }
  expect_error(sat_vap_pres_si(measured(500, 0.1)), "t_dry_bulb", class = "ricemath_psychro_error")
  expect_warning(sat_vap_pres_si(measured(199.9, 0.1)), "t_dry_bulb",
                 class = "ricemath_psychro_near_limit")
  expect_warning(sat_vap_pres_si(measured(0.01, 0.1)), "t_dry_bulb",
                 class = "ricemath_psychro_near_limit")
  expect_error(hum_ratio_from_t_wet_bulb_si(2, measured(0.05, 0.1), 101325),
               "unavailable", class = "ricemath_psychro_error")
})

test_that("Given a partial jump, When a bundle runs, Then unavailable reasons print", {
  result <- suppressWarnings(calc_from_rel_hum_si(measured(2, 0.05), measured(0.69, 0.01), 101325))
  expect_identical(result$t_wet_bulb, NA)
  expect_match(result$unavailable$t_wet_bulb, "jump")
  expect_s3_class(result$hum_ratio, "uncertain")
  expect_output(print(result), "jump")
})

test_that("Given correlated inputs, When combined, Then covariance reaches the seam analysis", {
  x <- measured(20, 0.2)
  result <- suppressWarnings(rel_hum_from_t_dew_point_si(x, x))
  expect_equal(result$std_dev, 0, tolerance = 1e-12)
})

test_that("Given negative zero, When measured, Then the nominal sign bit survives", {
  expect_identical(writeBin(dry_air_enthalpy_si(measured(-0, 0.1))$nominal, raw()),
                   writeBin(dry_air_enthalpy_si(-0), raw()))
})
