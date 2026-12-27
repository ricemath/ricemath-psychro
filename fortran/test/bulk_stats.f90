! Bulk call with statistics. Inputs come from a counter (no stored fixture values); every 7th
! row is NaN and fails. The reference is a second pass over the plain column.
program bulk_stats
    use, intrinsic :: iso_c_binding
    use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
    use ricemath_psychro_bulk
    implicit none
    integer, parameter :: n = 1000, cut = 400
    real(c_double) :: t(n), w(n), out(n), good_sum, nan
    integer(c_int32_t) :: st(n), ids(n), code
    integer :: i, bad, ngood, nbelow
    type(psychro_stats) :: whole, a, b, e
    type(rm_summary) :: s
    bad = 0
    nan = ieee_value(nan, ieee_quiet_nan)
    do i = 1, n
        t(i) = merge(nan, real(mod(i - 1, 45), c_double), mod(i - 1, 7) == 3)
        w(i) = 0.002_c_double + 0.00001_c_double * mod(i - 1, 100)
        ids(i) = int(mod(i - 1, 2), c_int32_t)
    end do
    ! the plain call: no statistics argument
    code = psychro_bulk_moist_air_enthalpy_si(t, w, out, st)
    call check(code == 0, "plain call code")
    good_sum = 0.0_c_double; ngood = 0; nbelow = 0
    do i = 1, n
        if (st(i) == 0) then
            ngood = ngood + 1; good_sum = good_sum + out(i)
            if (out(i) < 50000.0_c_double) nbelow = nbelow + 1
        end if
    end do
    call check(ngood == n - count(st /= 0) .and. count(st /= 0) == count(t /= t), "failed rows")
    ! all statistics, no stored column
    call check(psychro_stats_init(whole, summary=.true., limits=[50000.0_c_double], low=0.0_c_double, &
        high=100000.0_c_double, bins=10, group_ids=ids, n_groups=2) == 0, "init")
    code = psychro_bulk_moist_air_enthalpy_si(t, w, stats=whole)
    call check(code == 0, "stats call code")
    s = psychro_stats_summary(whole, 0)
    call check(s%count == ngood .and. s%failed == n - ngood, "count and failed")
    call check(abs(s%mean - good_sum / ngood) <= 1.0e-9_c_double * abs(s%mean), "mean")
    call check(out(s%max_row + 1) == s%max .and. s%max == maxval(out, st == 0), "max")
    call check(whole%raw%below(1) == nbelow .and. whole%raw%at_or_above(1) == ngood - nbelow, "limit")
    call check(sum(whole%counts) + whole%raw%hist_below + whole%raw%hist_above == ngood, "histogram")
    call check(whole%groups(1)%count + whole%groups(2)%count == ngood, "groups")
    ! two parts, then merge; the second part is empty in the last check
    call check(psychro_stats_init(a, .true., [50000.0_c_double], 0.0_c_double, 100000.0_c_double, 10, ids, 2) == 0, "a")
    call check(psychro_stats_init(b, .true., [50000.0_c_double], 0.0_c_double, 100000.0_c_double, 10, ids, 2) == 0, "b")
    call check(psychro_bulk_moist_air_enthalpy_si(t(1:cut), w(1:cut), stats=a) == 0, "part a")
    call check(psychro_bulk_moist_air_enthalpy_si(t(cut + 1:n), w(cut + 1:n), stats=b, &
        first_row=int(cut, c_int64_t)) == 0, "part b")
    call check(psychro_stats_merge(a, b) == 0, "merge")
    s = psychro_stats_summary(a, 0)
    call check(s%count == whole%raw%summary%count .and. s%max_row == whole%raw%summary%max_row &
        .and. s%min_row == whole%raw%summary%min_row, "merged summary")
    call check(all(a%counts == whole%counts) .and. a%raw%below(1) == whole%raw%below(1), "merged counts")
    call check(a%groups(2)%count == whole%groups(2)%count, "merged groups")
    call check(psychro_stats_init(e, .true., [50000.0_c_double], 0.0_c_double, 100000.0_c_double, 10, ids, 2) == 0, "e")
    call check(psychro_stats_merge(whole, e) == 0 .and. whole%raw%summary%count == ngood, "empty part")
    ! status codes of the C library: options that differ give 11, too many limits give 11
    call check(psychro_stats_init(e, limits=[1.0_c_double, 2.0_c_double]) == 0, "e2")
    call check(psychro_stats_merge(a, e) == 11, "merge refused")
    call check(psychro_stats_init(e, limits=[(real(i, c_double), i=1, 9)]) == 11, "nine limits")
    call check(psychro_stats_init(e, low=5.0_c_double, high=1.0_c_double, bins=4, summary=.true.) == 0, "bad range")
    code = psychro_bulk_moist_air_enthalpy_si(t, w, stats=e)
    call check(code == 11, "histogram range refused")
    if (bad /= 0) stop 1
    print "(A)", "bulk_stats: ok"
contains
    subroutine check(ok, what)
        logical, intent(in) :: ok
        character(len=*), intent(in) :: what
        if (.not. ok) then
            print "(2A)", "FAIL: ", what
            bad = bad + 1
        end if
    end subroutine check
end program bulk_stats
