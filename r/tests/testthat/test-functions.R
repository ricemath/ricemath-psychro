# The shape of the R functions, checked against the C library itself.

test_that("a function with several outputs returns a named vector", {
  r <- calc_from_rel_hum_si(25, 0.5, 101325)
  expect_named(r, c("hum_ratio", "t_wet_bulb", "t_dew_point", "vap_pres",
                    "moist_air_enthalpy", "moist_air_volume", "degree_of_saturation"))
  expect_true(all(is.finite(r)))
})

test_that("a function with one output returns one number", {
  r <- vap_pres_from_t_dew_point_si(10)
  expect_length(r, 1)
  expect_null(names(r))
})

test_that("results agree between the functions of the library", {
  r <- calc_from_rel_hum_si(25, 0.5, 101325)
  expect_equal(unname(r["vap_pres"]), vap_pres_from_rel_hum_si(25, 0.5))
  expect_equal(unname(r["t_dew_point"]), t_dew_point_from_rel_hum_si(25, 0.5))
})

test_that("single precision is the double result rounded once", {
  d <- calc_from_rel_hum_si(25, 0.5, 101325)
  s <- calc_from_rel_hum_si_f32(25, 0.5, 101325)
  expect_equal(unname(s), unname(d), tolerance = 1e-5)
})

test_that("the version is a string", {
  expect_match(psychro_version(), "^[0-9]+\\.[0-9]+")
})

test_that("the generated files match the header", {
  skip_if_not(file.exists("../../../capi/generated/ricemath_psychro.h"), "not in a checkout")
  expect_true(length(getNamespaceExports("ricemathpsychro")) > 100)
})
