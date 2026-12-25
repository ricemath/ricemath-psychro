! Fortran 2008 interfaces to the comfort indices and air processes with a standard deviation.
! Written by hand over capi/generated/ricemath_psychro_comfort_uncertain.h.
! A function returns a status: 0 is success. Inputs are structs by value (value, std_dev),
! outputs are structs by reference. fit_uncertainty is in the unit of the result.
module ricemath_psychro_comfort_uncertain
    use, intrinsic :: iso_c_binding, only: c_double, c_float, c_int32_t
    implicit none
    private
    public :: rm_measured, rm_measured_f32, rm_measured_out, rm_measured_out_f32
    public :: rm_psychro_mix_result_u, rm_psychro_coil_loads_u
    public :: psychro_heat_index_f_u, psychro_heat_index_f_u_f32
    public :: psychro_heat_index_c_u, psychro_heat_index_c_u_f32
    public :: psychro_wind_chill_f_u, psychro_wind_chill_f_u_f32
    public :: psychro_wind_chill_c_u, psychro_wind_chill_c_u_f32
    public :: psychro_humidex_u, psychro_humidex_u_f32
    public :: psychro_humidex_from_rh_u, psychro_humidex_from_rh_u_f32
    public :: psychro_mix_streams_si_u, psychro_coil_loads_si_u

    type, bind(C) :: rm_measured
        real(c_double) :: value
        real(c_double) :: std_dev
    end type rm_measured

    type, bind(C) :: rm_measured_f32
        real(c_float) :: value
        real(c_float) :: std_dev
    end type rm_measured_f32

    type, bind(C) :: rm_measured_out
        real(c_double) :: value
        real(c_double) :: std_dev
        integer(c_int32_t) :: note
    end type rm_measured_out

    type, bind(C) :: rm_measured_out_f32
        real(c_float) :: value
        real(c_float) :: std_dev
        integer(c_int32_t) :: note
    end type rm_measured_out_f32

    type, bind(C) :: rm_psychro_mix_result_u
        type(rm_measured_out) :: dry_air_flow, t_dry_bulb, hum_ratio, enthalpy, rel_hum
        integer(c_int32_t) :: fog
    end type rm_psychro_mix_result_u

    type, bind(C) :: rm_psychro_coil_loads_u
        type(rm_measured_out) :: condensate_flow, total, sensible, latent, sensible_heat_ratio
    end type rm_psychro_coil_loads_u

    interface
        function psychro_heat_index_f_u(t_f, rel_hum, fit_uncertainty, out) &
            bind(C, name="rm_psychro_heat_index_f_u") result(code)
            import
            type(rm_measured), value :: t_f
            type(rm_measured), value :: rel_hum
            real(c_double), value :: fit_uncertainty
            type(rm_measured_out), intent(out) :: out
            integer(c_int32_t) :: code
        end function

        function psychro_heat_index_f_u_f32(t_f, rel_hum, fit_uncertainty, out) &
            bind(C, name="rm_psychro_heat_index_f_u_f32") result(code)
            import
            type(rm_measured_f32), value :: t_f
            type(rm_measured_f32), value :: rel_hum
            real(c_double), value :: fit_uncertainty
            type(rm_measured_out_f32), intent(out) :: out
            integer(c_int32_t) :: code
        end function

        function psychro_heat_index_c_u(t_c, rel_hum, fit_uncertainty, out) &
            bind(C, name="rm_psychro_heat_index_c_u") result(code)
            import
            type(rm_measured), value :: t_c
            type(rm_measured), value :: rel_hum
            real(c_double), value :: fit_uncertainty
            type(rm_measured_out), intent(out) :: out
            integer(c_int32_t) :: code
        end function

        function psychro_heat_index_c_u_f32(t_c, rel_hum, fit_uncertainty, out) &
            bind(C, name="rm_psychro_heat_index_c_u_f32") result(code)
            import
            type(rm_measured_f32), value :: t_c
            type(rm_measured_f32), value :: rel_hum
            real(c_double), value :: fit_uncertainty
            type(rm_measured_out_f32), intent(out) :: out
            integer(c_int32_t) :: code
        end function

        function psychro_wind_chill_f_u(t_f, v_mph, fit_uncertainty, out) &
            bind(C, name="rm_psychro_wind_chill_f_u") result(code)
            import
            type(rm_measured), value :: t_f
            type(rm_measured), value :: v_mph
            real(c_double), value :: fit_uncertainty
            type(rm_measured_out), intent(out) :: out
            integer(c_int32_t) :: code
        end function

        function psychro_wind_chill_f_u_f32(t_f, v_mph, fit_uncertainty, out) &
            bind(C, name="rm_psychro_wind_chill_f_u_f32") result(code)
            import
            type(rm_measured_f32), value :: t_f
            type(rm_measured_f32), value :: v_mph
            real(c_double), value :: fit_uncertainty
            type(rm_measured_out_f32), intent(out) :: out
            integer(c_int32_t) :: code
        end function

        function psychro_wind_chill_c_u(t_c, v_kmh, fit_uncertainty, out) &
            bind(C, name="rm_psychro_wind_chill_c_u") result(code)
            import
            type(rm_measured), value :: t_c
            type(rm_measured), value :: v_kmh
            real(c_double), value :: fit_uncertainty
            type(rm_measured_out), intent(out) :: out
            integer(c_int32_t) :: code
        end function

        function psychro_wind_chill_c_u_f32(t_c, v_kmh, fit_uncertainty, out) &
            bind(C, name="rm_psychro_wind_chill_c_u_f32") result(code)
            import
            type(rm_measured_f32), value :: t_c
            type(rm_measured_f32), value :: v_kmh
            real(c_double), value :: fit_uncertainty
            type(rm_measured_out_f32), intent(out) :: out
            integer(c_int32_t) :: code
        end function

        function psychro_humidex_u(t_c, dew_point_c, fit_uncertainty, out) &
            bind(C, name="rm_psychro_humidex_u") result(code)
            import
            type(rm_measured), value :: t_c
            type(rm_measured), value :: dew_point_c
            real(c_double), value :: fit_uncertainty
            type(rm_measured_out), intent(out) :: out
            integer(c_int32_t) :: code
        end function

        function psychro_humidex_u_f32(t_c, dew_point_c, fit_uncertainty, out) &
            bind(C, name="rm_psychro_humidex_u_f32") result(code)
            import
            type(rm_measured_f32), value :: t_c
            type(rm_measured_f32), value :: dew_point_c
            real(c_double), value :: fit_uncertainty
            type(rm_measured_out_f32), intent(out) :: out
            integer(c_int32_t) :: code
        end function

        function psychro_humidex_from_rh_u(t_c, rel_hum, fit_uncertainty, out) &
            bind(C, name="rm_psychro_humidex_from_rh_u") result(code)
            import
            type(rm_measured), value :: t_c
            type(rm_measured), value :: rel_hum
            real(c_double), value :: fit_uncertainty
            type(rm_measured_out), intent(out) :: out
            integer(c_int32_t) :: code
        end function

        function psychro_humidex_from_rh_u_f32(t_c, rel_hum, fit_uncertainty, out) &
            bind(C, name="rm_psychro_humidex_from_rh_u_f32") result(code)
            import
            type(rm_measured_f32), value :: t_c
            type(rm_measured_f32), value :: rel_hum
            real(c_double), value :: fit_uncertainty
            type(rm_measured_out_f32), intent(out) :: out
            integer(c_int32_t) :: code
        end function

        function psychro_mix_streams_si_u(m1, t1, w1, m2, t2, w2, pressure, out) &
            bind(C, name="rm_psychro_mix_streams_si_u") result(code)
            import
            type(rm_measured), value :: m1, t1, w1, m2, t2, w2
            real(c_double), value :: pressure
            type(rm_psychro_mix_result_u), intent(out) :: out
            integer(c_int32_t) :: code
        end function

        function psychro_coil_loads_si_u(m, t_in, w_in, t_out, w_out, t_condensate, out) &
            bind(C, name="rm_psychro_coil_loads_si_u") result(code)
            import
            type(rm_measured), value :: m, t_in, w_in, t_out, w_out, t_condensate
            type(rm_psychro_coil_loads_u), intent(out) :: out
            integer(c_int32_t) :: code
        end function
    end interface
end module ricemath_psychro_comfort_uncertain
