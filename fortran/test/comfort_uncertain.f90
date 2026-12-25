! Replay of the uncertain comfort reference rows (1e-8 relative, as the Rust test), the process
! forms and one invalid input for each function. The path of the repository root is in the
! environment variable RICEMATH_PSYCHRO_ROOT, or the current folder is the Fortran folder.
program comfort_uncertain
    use, intrinsic :: iso_c_binding
    use ricemath_psychro_comfort_uncertain
    use ricemath_psychro_comfort, only: psychro_heat_index_c
    implicit none
    integer :: unit, ios, bad, rows(4), k, st
    character(len=1024) :: path, line
    character(len=40) :: name
    real(c_double) :: x(6), plain
    type(rm_measured_out) :: r
    type(rm_psychro_mix_result_u) :: mix
    type(rm_psychro_coil_loads_u) :: coil
    type(rm_measured) :: a, b, nan, ok
    integer(c_int32_t) :: code
    bad = 0; rows = 0
    call get_environment_variable("RICEMATH_PSYCHRO_ROOT", path, status=st)
    if (st /= 0) path = ".."
    open (newunit=unit, file=trim(path)//"/tests/fixtures/comfort/comfort.tsv", status="old", action="read")
    do
        read (unit, "(A)", iostat=ios) line
        if (ios /= 0) exit
        if (line(1:1) == "#") cycle
        read (line, *, iostat=ios) name
        if (ios /= 0) cycle
        k = 0
        select case (trim(name))
        case ("heat_index_f_u"); k = 1
        case ("wind_chill_f_u"); k = 2
        case ("wind_chill_c_u"); k = 3
        case ("humidex_u"); k = 4
        end select
        if (k == 0) cycle
        read (line, *) name, x
        a = rm_measured(x(1), x(3)); b = rm_measured(x(2), x(4))
        code = -1
        select case (k)
        case (1); code = psychro_heat_index_f_u(a, b, x(5), r)
        case (2); code = psychro_wind_chill_f_u(a, b, x(5), r)
        case (3); code = psychro_wind_chill_c_u(a, b, x(5), r)
        case (4); code = psychro_humidex_u(a, b, x(5), r)
        end select
        rows(k) = rows(k) + 1
        if (code /= 0 .or. abs(r%std_dev - x(6)) > 1.0d-8 * max(abs(x(6)), 1.0d-3)) then
            bad = bad + 1; print *, "FAIL ", trim(name), x, r%std_dev
        end if
    end do
    close (unit)
    if (any(rows /= 50)) then
        bad = bad + 1; print *, "FAIL row counts", rows
    end if
    code = psychro_heat_index_c_u(rm_measured(35.0d0, 0.5d0), rm_measured(0.6d0, 0.03d0), 0.7d0, r)
    if (psychro_heat_index_c(35.0d0, 0.6d0, plain) /= 0 .or. code /= 0) bad = bad + 1
    if (r%value /= plain .or. r%std_dev < 0.7d0) then
        bad = bad + 1; print *, "FAIL heat_index_c_u value"
    end if
    code = psychro_humidex_from_rh_u(rm_measured(30.0d0, 0.5d0), rm_measured(0.6d0, 0.03d0), 0.0d0, r)
    if (code /= 0 .or. r%std_dev <= 0.0d0) then
        bad = bad + 1; print *, "FAIL humidex_from_rh_u"
    end if
    code = psychro_mix_streams_si_u(rm_measured(1.0d0, 0.01d0), rm_measured(5.0d0, 0.2d0), &
        rm_measured(0.004d0, 0.0002d0), rm_measured(2.0d0, 0.01d0), rm_measured(25.0d0, 0.2d0), &
        rm_measured(0.010d0, 0.0002d0), 101325.0d0, mix)
    if (code /= 0 .or. mix%t_dry_bulb%std_dev <= 0.0d0 .or. &
        abs(mix%dry_air_flow%std_dev - sqrt(2.0d0) * 0.01d0) > 1.0d-6) then
        bad = bad + 1; print *, "FAIL mix_streams_u"
    end if
    code = psychro_coil_loads_si_u(rm_measured(1.0d0, 0.01d0), rm_measured(30.0d0, 0.2d0), &
        rm_measured(0.014d0, 0.0002d0), rm_measured(12.0d0, 0.2d0), rm_measured(0.0085d0, 0.0002d0), &
        rm_measured(12.0d0, 0.5d0), coil)
    if (code /= 0 .or. coil%total%std_dev <= 0.0d0) then
        bad = bad + 1; print *, "FAIL coil_loads_u"
    end if
    ! Invalid input: a negative standard deviation gives a nonzero status for each function.
    nan = rm_measured(10.0d0, -1.0d0); ok = rm_measured(0.5d0, 0.0d0)
    if (psychro_heat_index_f_u(nan, ok, 0.0d0, r) == 0) bad = bad + 1
    if (psychro_heat_index_c_u(nan, ok, 0.0d0, r) == 0) bad = bad + 1
    if (psychro_wind_chill_f_u(nan, ok, 0.0d0, r) == 0) bad = bad + 1
    if (psychro_wind_chill_c_u(nan, ok, 0.0d0, r) == 0) bad = bad + 1
    if (psychro_humidex_u(nan, ok, 0.0d0, r) == 0) bad = bad + 1
    if (psychro_humidex_from_rh_u(nan, ok, 0.0d0, r) == 0) bad = bad + 1
    if (psychro_mix_streams_si_u(nan, ok, ok, ok, ok, ok, 101325.0d0, mix) == 0) bad = bad + 1
    if (psychro_coil_loads_si_u(nan, ok, ok, ok, ok, ok, coil) == 0) bad = bad + 1
    if (bad /= 0) then
        print *, "comfort_uncertain: ", bad, " failures"
        stop 1
    end if
    print *, "comfort_uncertain: ok"
end program comfort_uncertain
