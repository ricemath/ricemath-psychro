# Input that the C library rejects gives an R error; the process goes on.

test_that("an input out of range raises an error that names the input and the kind", {
  e <- tryCatch(calc_from_rel_hum_si(500, 0.5, 101325), error = function(e) e)
  expect_s3_class(e, "ricemath_psychro_error")
  expect_identical(e$kind, "out_of_range")
  expect_identical(e$input, "t_dry_bulb")
  expect_match(conditionMessage(e), "t_dry_bulb")
  # the process is still alive and a good call still works
  expect_length(calc_from_rel_hum_si(25, 0.5, 101325), 7)
})

test_that("the error names the second and the third input", {
  e2 <- tryCatch(calc_from_rel_hum_si(25, 2, 101325), error = function(e) e)
  expect_identical(e2$input, "rel_hum")
  e3 <- tryCatch(calc_from_rel_hum_si(25, 0.5, -1), error = function(e) e)
  expect_identical(e3$input, "pressure")
})

test_that("a number that is not finite is an error, not a stop of the process", {
  expect_error(calc_from_rel_hum_si(NaN, 0.5, 101325), class = "ricemath_psychro_error")
  expect_error(calc_from_rel_hum_si(NA_real_, 0.5, 101325), class = "ricemath_psychro_error")
  expect_error(calc_from_rel_hum_si(Inf, 0.5, 101325), class = "ricemath_psychro_error")
})

test_that("an input that is not one number is an R error", {
  expect_error(calc_from_rel_hum_si("a", 0.5, 101325), "one number")
  expect_error(calc_from_rel_hum_si(c(1, 2), 0.5, 101325), "one number")
  expect_error(calc_from_rel_hum_si(NULL, 0.5, 101325), "one number")
  expect_error(calc_from_rel_hum_si(25, 0.5), "argument")
})

test_that("the single-precision and the IP functions give errors too", {
  expect_error(calc_from_rel_hum_si_f32(500, 0.5, 101325), class = "ricemath_psychro_error")
  expect_error(calc_from_rel_hum_ip(1000, 0.5, 14.7), class = "ricemath_psychro_error")
})
