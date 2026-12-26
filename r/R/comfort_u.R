# Comfort indices and air processes for numbers with a standard deviation.
# Written by hand over capi/generated/ricemath_psychro_comfort_uncertain.h.
# Each input is a pair c(value, std_dev). The inputs are independent. fit_uncertainty is in
# the unit of the result. A comfort function returns c(value, std_dev, note). A process
# returns a matrix with one row for each output and the columns value, std_dev and note.

.rm_comfort_u <- function(name, args, fit, in_names) {
  ok <- vapply(args, function(a) is.numeric(a) && length(a) == 2L, logical(1))
  if (!all(ok)) {
    stop("each input must be c(value, std_dev)", call. = FALSE)
  }
  if (!is.numeric(fit) || length(fit) != 1L) {
    stop("the last argument must be one number", call. = FALSE)
  }
  v <- vapply(args, function(a) as.double(a[[1]]), numeric(1))
  s <- vapply(args, function(a) as.double(a[[2]]), numeric(1))
  res <- .Call(rm_r_comfort_u, name, unname(v), unname(s), as.double(fit))
  if (is.integer(res)) {
    .rm_stop(res, in_names)
  }
  res
}

.rm_comfort_u_one <- function(name, a, b, fit_uncertainty, in_names) {
  r <- .rm_comfort_u(name, list(a, b), fit_uncertainty, in_names)
  stats::setNames(r, c("value", "std_dev", "note"))
}

#' heat_index_f with a standard deviation; fit_uncertainty in the result unit.
#' @export
heat_index_f_u <- function(t_f, rel_hum, fit_uncertainty = 0) {
  .rm_comfort_u_one("heat_index_f", t_f, rel_hum, fit_uncertainty, c("t_f", "rel_hum"))
}

#' heat_index_c with a standard deviation; fit_uncertainty in the result unit.
#' @export
heat_index_c_u <- function(t_c, rel_hum, fit_uncertainty = 0) {
  .rm_comfort_u_one("heat_index_c", t_c, rel_hum, fit_uncertainty, c("t_c", "rel_hum"))
}

#' wind_chill_f with a standard deviation; fit_uncertainty in the result unit.
#' @export
wind_chill_f_u <- function(t_f, v_mph, fit_uncertainty = 0) {
  .rm_comfort_u_one("wind_chill_f", t_f, v_mph, fit_uncertainty, c("t_f", "v_mph"))
}

#' wind_chill_c with a standard deviation; fit_uncertainty in the result unit.
#' @export
wind_chill_c_u <- function(t_c, v_kmh, fit_uncertainty = 0) {
  .rm_comfort_u_one("wind_chill_c", t_c, v_kmh, fit_uncertainty, c("t_c", "v_kmh"))
}

#' humidex with a standard deviation; fit_uncertainty in the result unit.
#' @export
humidex_u <- function(t_c, dew_point_c, fit_uncertainty = 0) {
  .rm_comfort_u_one("humidex", t_c, dew_point_c, fit_uncertainty, c("t_c", "dew_point_c"))
}

#' humidex_from_rh with a standard deviation; fit_uncertainty in the result unit.
#' @export
humidex_from_rh_u <- function(t_c, rel_hum, fit_uncertainty = 0) {
  .rm_comfort_u_one("humidex_from_rh", t_c, rel_hum, fit_uncertainty, c("t_c", "rel_hum"))
}

.rm_matrix <- function(x, rows) {
  m <- matrix(x[seq_len(3L * length(rows))], ncol = 3L, byrow = TRUE,
              dimnames = list(rows, c("value", "std_dev", "note")))
  m
}

#' Mix two streams (SI) with a standard deviation for each output. The pressure is in Pa.
#' @return A list: \code{outputs} (matrix) and \code{fog} (logical).
#' @export
mix_streams_u <- function(m1, t1, w1, m2, t2, w2, pressure) {
  r <- .rm_comfort_u("mix_streams", list(m1, t1, w1, m2, t2, w2), pressure,
                     c("m1", "t1", "w1", "m2", "t2", "w2"))
  list(outputs = .rm_matrix(r, c("dry_air_flow", "t_dry_bulb", "hum_ratio", "enthalpy", "rel_hum")),
       fog = r[[16]] != 0)
}

#' Loads of a cooling and dehumidifying coil (SI) with a standard deviation for each output.
#' @return A matrix with one row for each output.
#' @export
coil_loads_u <- function(m, t_in, w_in, t_out, w_out, t_condensate) {
  r <- .rm_comfort_u("coil_loads", list(m, t_in, w_in, t_out, w_out, t_condensate), 0,
                     c("m", "t_in", "w_in", "t_out", "w_out", "t_condensate"))
  .rm_matrix(r, c("condensate_flow", "total", "sensible", "latent", "sensible_heat_ratio"))
}
