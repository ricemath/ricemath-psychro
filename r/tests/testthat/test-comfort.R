# Replay of the reference rows of the comfort and air process functions.

root <- normalizePath(file.path("..", "..", ".."), mustWork = FALSE)
tsv <- file.path(root, "tests", "fixtures", "comfort", "comfort.tsv")

test_that("comfort reference rows replay", {
  skip_if_not(file.exists(tsv), "repository fixtures not present")
  rows <- readLines(tsv)
  rows <- rows[!startsWith(rows, "#")]
  plain <- c("heat_index_f", "heat_index_c", "wind_chill_f", "wind_chill_c", "humidex")
  n <- 0L
  for (line in rows) {
    f <- strsplit(line, "\t", fixed = TRUE)[[1]]
    if (!(f[1] %in% plain)) next
    got <- get(f[1])(as.numeric(f[2]), as.numeric(f[3]))
    want <- as.numeric(f[4])
    expect_lt(abs(got - want), 1e-9 * max(abs(want), 1e-3))
    n <- n + 1L
  }
  expect_gt(n, 0L)
})

test_that("a rejected comfort input is an error of the package class", {
  expect_error(humidex_from_rh(30, 5), class = "ricemath_psychro_error")
  expect_equal(humidex_band(35), 2)
})

test_that("a process with several outputs returns a named vector", {
  r <- humidify_adiabatic_si(30, 0.005, 0.8, 101325)
  expect_named(r, c("t_dry_bulb", "hum_ratio", "enthalpy", "rel_hum"))
})
