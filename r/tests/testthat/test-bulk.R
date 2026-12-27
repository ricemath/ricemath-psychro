# Bulk call with statistics. Inputs come from a counter (no stored fixture values); every 7th
# row is NaN and fails. The reference is a second pass over the plain column in R.

n <- 1000L
i <- seq_len(n) - 1L
t_db <- ifelse(i %% 7L == 3L, NaN, as.double(i %% 45L))
w <- 0.002 + 0.00001 * (i %% 100L)

test_that("the plain bulk call is a column call with no statistics", {
  r <- psychro_bulk("moist_air_enthalpy", t_db, w)
  expect_null(r$stats)
  expect_length(r$values, n)
  ok <- r$status == 0L
  expect_equal(sum(!ok), sum(is.nan(t_db)))
  expect_true(all(is.nan(r$values[!ok])))
})

test_that("statistics agree with a second pass over the results", {
  plain <- psychro_bulk("moist_air_enthalpy", t_db, w)
  good <- plain$values[plain$status == 0L]
  r <- psychro_bulk("moist_air_enthalpy", t_db, w, summary = TRUE, limits = 50000,
                    histogram = c(0, 100000, 10), groups = i %% 3L, values = FALSE)
  s <- r$stats$summary
  expect_equal(s$count, length(good))
  expect_equal(s$failed, sum(plain$status != 0L))
  expect_equal(s$mean, mean(good), tolerance = 1e-12)
  expect_equal(s$std_dev, sd(good), tolerance = 1e-12)
  expect_equal(s$min, min(good))
  expect_equal(s$max, max(good))
  expect_equal(plain$values[s$max_row + 1L], s$max)
  expect_equal(r$stats$limits$below, sum(good < 50000))
  expect_equal(r$stats$limits$at_or_above, sum(good >= 50000))
  h <- r$stats$histogram
  expect_equal(sum(h$counts) + h$below + h$above, length(good))
  expect_length(r$stats$groups, 3L)
  expect_equal(sum(vapply(r$stats$groups, function(g) g$count, 1)), length(good))
  expect_null(r$values)
})

test_that("the merge of two parts equals one call, and a part may be empty", {

  whole <- psychro_bulk("moist_air_enthalpy", t_db, w, summary = TRUE, limits = c(40000, 60000),
                        histogram = c(0, 100000, 8), groups = i %% 2L, values = FALSE)
  cut <- 400L
  # Group numbers are given for the whole file; the second part continues at row `cut`.
  a <- psychro_bulk("moist_air_enthalpy", t_db[1:cut], w[1:cut], summary = TRUE,
                    limits = c(40000, 60000), histogram = c(0, 100000, 8),
                    groups = i %% 2L, n_groups = 2L, values = FALSE)
  b <- psychro_bulk("moist_air_enthalpy", t_db[-(1:cut)], w[-(1:cut)], summary = TRUE,
                    limits = c(40000, 60000), histogram = c(0, 100000, 8),
                    groups = i %% 2L, n_groups = 2L, first_row = cut, values = FALSE)
  m <- psychro_bulk_merge(a, b)
  for (f in c("count", "failed", "min", "min_row", "max", "max_row")) {
    expect_equal(m$stats$summary[[f]], whole$stats$summary[[f]], info = f)
  }
  expect_equal(m$stats$summary$mean, whole$stats$summary$mean, tolerance = 1e-12)
  expect_equal(m$stats$summary$std_dev, whole$stats$summary$std_dev, tolerance = 1e-12)
  expect_equal(m$stats$limits$below, whole$stats$limits$below)
  expect_equal(m$stats$histogram$counts, whole$stats$histogram$counts)
  for (g in 1:2) {
    expect_equal(m$stats$groups[[g]]$count, whole$stats$groups[[g]]$count)
    expect_equal(m$stats$groups[[g]]$max_row, whole$stats$groups[[g]]$max_row)
  }
  # an empty part changes nothing
  e <- psychro_bulk("moist_air_enthalpy", numeric(0), numeric(0), summary = TRUE,
                    limits = c(40000, 60000), histogram = c(0, 100000, 8),
                    groups = integer(0), n_groups = 2L, values = FALSE)
  m2 <- psychro_bulk_merge(whole, e)
  expect_equal(m2$stats$summary$count, whole$stats$summary$count)
  expect_equal(m2$stats$summary$mean, whole$stats$summary$mean)
})

test_that("a call that the C library rejects reports its status code", {
  e <- tryCatch(psychro_bulk("moist_air_enthalpy", t_db, w, limits = as.double(1:9)),
                error = function(e) e)
  expect_match(conditionMessage(e), "at most 8")
  e <- tryCatch(psychro_bulk("moist_air_enthalpy", t_db, w, summary = TRUE,
                             histogram = c(5, 1, 4)), error = function(e) e)
  expect_s3_class(e, "ricemath_psychro_error")
  expect_identical(e$code, 11L)
  r <- psychro_bulk("moist_air_enthalpy", c(25, NaN), c(0.01, 0.01), summary = TRUE)
  expect_identical(r$status[1], 0L)
  expect_false(identical(r$status[2], 0L))
  expect_equal(r$stats$summary$failed, 1)
})
