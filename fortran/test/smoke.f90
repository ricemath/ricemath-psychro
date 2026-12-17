! Direct tests of the binding without fixtures: a success, an error that does not stop
! the process, the error names, and the version text.
program smoke
    use ricemath_psychro
    implicit none
    real(c_double) :: w, tw, td, pw, h, v, ds
    real(c_float) :: w32, a32(6)
    integer(c_int32_t) :: code
    integer :: failures

    failures = 0
    code = psychro_calc_from_rel_hum_si(25.0_c_double, 0.5_c_double, 101325.0_c_double, &
                                        w, tw, td, pw, h, v, ds)
    call expect(code == 0, "success status")
    call expect(abs(w - 0.0099) < 5.0e-4_c_double, "humidity ratio near 0.0099")
    call expect(td < 25.0_c_double .and. td > 10.0_c_double, "dew point below dry bulb")

    ! Out of range input: status is not 0, the outputs stay unchanged, the run goes on.
    w = -1.0_c_double
    code = psychro_calc_from_rel_hum_si(-500.0_c_double, 0.5_c_double, 101325.0_c_double, &
                                        w, tw, td, pw, h, v, ds)
    call expect(code /= 0, "error status for -500 degC")
    call expect(psychro_error_kind(code) == 1, "error kind is out_of_range")
    call expect(psychro_error_text(psychro_error_kind(code)) == "out_of_range", "kind name")
    call expect(w == -1.0_c_double, "no output written on error")

    ! The IP and f32 variants.
    code = psychro_calc_from_rel_hum_ip(77.0_c_double, 0.5_c_double, 14.696_c_double, &
                                        w, tw, td, pw, h, v, ds)
    call expect(code == 0, "IP status")
    code = psychro_calc_from_rel_hum_si_f32(25.0, 0.5, 101325.0, w32, a32(1), a32(2), &
                                            a32(3), a32(4), a32(5), a32(6))
    call expect(code == 0, "f32 status")
    call expect(abs(real(w32, c_double) - 0.0099_c_double) < 5.0e-4_c_double, "f32 humidity ratio")
    call expect(len(psychro_version()) > 0, "version text")
    if (failures > 0) stop 1
    write (*, '(a)') "smoke: ok"

contains

    subroutine expect(cond, label)
        logical, intent(in) :: cond
        character(len=*), intent(in) :: label
        if (.not. cond) then
            failures = failures + 1
            write (*, '(2a)') "FAIL: ", label
        end if
    end subroutine expect

end program smoke
