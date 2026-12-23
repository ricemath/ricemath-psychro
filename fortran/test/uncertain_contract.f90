! Contracts that require observation of caller-owned output storage.
program uncertain_contract
    use ricemath_psychro
    implicit none
    type(measured_result) :: out
    integer(c_int32_t) :: code
    real(c_double) :: malformed(1,2)
    out%value = 123
    out%std_dev = 456
    out%note = 789
    out%gradient = [321.0_c_double]
    malformed = 1
    code = psychro_sat_vap_pres_si(measured(25.0_c_double, 0.1_c_double), out, malformed)
    if (code /= 7) stop 1
    call unchanged()
    code = psychro_sat_vap_pres_si(measured(25.0_c_double, -1.0_c_double), out)
    if (mod(code, 256) /= 6) stop 2
    call unchanged()
    print *, 'Fortran errors preserve output and gradient: passed'
contains
    subroutine unchanged()
        if (out%value /= 123 .or. out%std_dev /= 456 .or. out%note /= 789) stop 3
        if (size(out%gradient) /= 1) stop 4
        if (out%gradient(1) /= 321) stop 5
    end subroutine unchanged
end program uncertain_contract
