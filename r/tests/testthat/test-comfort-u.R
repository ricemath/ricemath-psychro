# Replay of the uncertain comfort reference rows (1e-8 relative, as the Rust test), the
# process forms, and one invalid input for each function.

root <- normalizePath(file.path("..", "..", ".."), mustWork = FALSE)
tsv <- file.path(root, "tests", "fixtures", "comfort", "comfort.tsv")

test_that("uncertain comfort reference rows replay", {
  skip_if_not(file.exists(tsv), "repository fixtures not present")
  rows <- readLines(tsv)
  rows <- rows[!startsWith(rows, "#")]
  counts <- c(heat_index_f_u = 0L, wind_chill_f_u = 0L, wind_chill_c_u = 0L, humidex_u = 0L)
  for (line in rows) {
    f <- strsplit(line, "\t", fixed = TRUE)[[1]]
    if (!(f[1] %in% c("heat_index_f_u", "wind_chill_f_u", "wind_chill_c_u", "humidex_u"))) next
    x <- as.numeric(f[2:7])
    got <- get(f[1])(c(x[1], x[3]), c(x[2], x[4]), x[5])
    expect_lt(abs(got[["std_dev"]] - x[6]), 1e-8 * max(abs(x[6]), 1e-3))
    counts[f[1]] <- counts[f[1]] + 1L
  }
  expect_equal(unname(counts), rep(50L, 4L))
})

test_that("the value is the plain value", {
  r <- heat_index_c_u(c(35, 0.5), c(0.6, 0.03), 0.7)
  expect_identical(r[["value"]], heat_index_c(35, 0.6))
  expect_gte(r[["std_dev"]], 0.7)
  expect_gt(humidex_from_rh_u(c(30, 0.5), c(0.6, 0.03))[["std_dev"]], 0)
})

test_that("the process forms give deviations", {
  mix <- mix_streams_u(c(1, 0.01), c(5, 0.2), c(0.004, 0.0002), c(2, 0.01), c(25, 0.2),
                       c(0.010, 0.0002), 101325)
  expect_gt(mix$outputs["t_dry_bulb", "std_dev"], 0)
  expect_equal(mix$outputs["dry_air_flow", "std_dev"], sqrt(2) * 0.01, tolerance = 1e-6)
  coil <- coil_loads_u(c(1, 0.01), c(30, 0.2), c(0.014, 0.0002), c(12, 0.2), c(0.0085, 0.0002),
                       c(12, 0.5))
  expect_gt(coil["total", "std_dev"], 0)
})

test_that("an invalid input is an error of the package class", {
  bad <- c(10, -1)
  ok <- c(0.5, 0)
  for (f in list(heat_index_f_u, heat_index_c_u, wind_chill_f_u, wind_chill_c_u, humidex_u,
                 humidex_from_rh_u)) {
    expect_error(f(bad, ok), class = "ricemath_psychro_error")
  }
  expect_error(mix_streams_u(bad, ok, ok, ok, ok, ok, 101325), class = "ricemath_psychro_error")
  expect_error(coil_loads_u(bad, ok, ok, ok, ok, ok), class = "ricemath_psychro_error")
})
