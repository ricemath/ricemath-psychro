! Replays the fixture table of the repository through the Fortran binding. It is the Fortran
! port of capi/tests/replay.c. The table path is in RICEMATH_PSYCHRO_TABLE (made by the gate).
! One line for each fixture row (V value, E error code, I round trip, U unit check).
program replay
    use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
    use ricemath_psychro
    use replay_table
    implicit none
    character(len=:), allocatable :: path
    character(len=8192) :: line
    character(len=16) :: kind
    character(len=64) :: id, name, unit, prec
    integer :: u, ios, e, n, plen, pos
    integer :: passed(n_entries), failed(n_entries)
    logical :: bad, ok, status_bad
    integer :: total_fail, rows(2)

    call get_environment_variable("RICEMATH_PSYCHRO_TABLE", length=plen)
    if (plen == 0) then
        write (*, '(a)') "SKIPPED: set RICEMATH_PSYCHRO_TABLE to the replay table"
        stop 0
    end if
    allocate (character(len=plen) :: path)
    call get_environment_variable("RICEMATH_PSYCHRO_TABLE", path)
    call fill_table()
    passed = 0
    failed = 0
    status_bad = .false.
    open (newunit=u, file=path, status="old", action="read", iostat=ios)
    if (ios /= 0) then
        write (*, '(2a)') "FAIL: cannot open ", path
        stop 2
    end if
    do
        read (u, '(a)', iostat=ios) line
        if (ios /= 0) exit
        pos = 1
        kind = next()
        if (len_trim(kind) == 0) cycle
        id = next()
        name = next()
        unit = next()
        prec = next()
        bad = .false.
        e = find(trim(name), trim(unit), trim(prec))
        if (e == 0) then
            write (*, '(5a)') "FAIL ", trim(id), ": no function ", trim(name), " in the table"
            status_bad = .true.
            cycle
        end if
        ok = len_trim(kind) == 1 .and. index("VEIU", trim(kind)) > 0
        if (ok) ok = check(kind(1:1), e)
        if (ok) ok = (.not. bad) .and. len_trim(next()) == 0
        if (ok) then
            passed(e) = passed(e) + 1
        else
            write (*, '(7a)') "FAIL ", trim(id), " (", trim(name), " ", trim(unit), ")"
            failed(e) = failed(e) + 1
        end if
    end do
    close (u)
    rows = 0
    total_fail = 0
    do e = 1, n_entries
        n = merge(2, 1, entry_prec(e) == "f32")
        rows(n) = rows(n) + passed(e) + failed(e)
        total_fail = total_fail + failed(e)
        if (failed(e) > 0 .or. passed(e) + failed(e) == 0) then
            status_bad = .true.
            write (*, '(5a,i0,a,i0)') "FAIL ", trim(entry_name(e)), " ", entry_unit(e), &
                " ", passed(e), " passed, failed ", failed(e)
        end if
    end do
    write (*, '(a,i0,a,i0,a,i0,a,i0,a)') "total: ", rows(1), " f64 rows, ", rows(2), &
        " f32 rows, ", total_fail, " failed, ", n_entries, " functions"
    if (status_bad) stop 1

contains

    !> The next blank-separated token of the line (empty when there is none).
    function next() result(t)
        character(len=64) :: t
        integer :: s
        t = ""
        do while (pos <= len(line))
            if (line(pos:pos) /= " ") exit
            pos = pos + 1
        end do
        s = pos
        do while (pos <= len(line))
            if (line(pos:pos) == " ") exit
            pos = pos + 1
        end do
        if (pos > s) t = line(s:min(pos - 1, s + 63))
    end function next

    function find(nm, un, pr) result(idx)
        character(len=*), intent(in) :: nm, un, pr
        integer :: idx, k
        idx = 0
        do k = 1, n_entries
            if (trim(entry_name(k)) == nm .and. trim(entry_unit(k)) == un .and. &
                trim(entry_prec(k)) == pr) then
                idx = k
                return
            end if
        end do
    end function find

    !> Read a number from a token. A single-precision entry reads it as a single.
    function number(tok, single) result(v)
        character(len=*), intent(in) :: tok
        logical, intent(in) :: single
        real(c_double) :: v
        real :: r
        integer :: st
        v = 0.0_c_double
        if (len_trim(tok) == 0) then
            bad = .true.
            return
        end if
        if (single) then
            read (tok, *, iostat=st) r
            v = real(r, c_double)
        else
            read (tok, *, iostat=st) v
        end if
        if (st /= 0) bad = .true.
    end function number

    function integer_of(tok) result(k)
        character(len=*), intent(in) :: tok
        integer :: k, st
        k = 0
        read (tok, *, iostat=st) k
        if (st /= 0 .or. len_trim(tok) == 0) bad = .true.
    end function integer_of

    function is_single(k) result(s)
        integer, intent(in) :: k
        logical :: s
        s = trim(entry_prec(k)) == "f32"
    end function is_single

    !> Read the inputs of the line and call entry k.
    function run(k, out) result(code)
        integer, intent(in) :: k
        real(c_double), intent(out) :: out(8)
        integer(c_int32_t) :: code
        real(c_double) :: inp(8)
        integer :: j
        inp = 0.0_c_double
        do j = 1, entry_n_in(k)
            inp(j) = number(next(), is_single(k))
        end do
        code = call_entry(k, inp, out)
    end function run

    !> Reads "k want a s" and checks output k.
    function output_ok(k, out, ktext, tol) result(r)
        integer, intent(in) :: k
        real(c_double), intent(in) :: out(8), tol
        character(len=*), intent(in) :: ktext
        logical :: r
        integer :: j
        real(c_double) :: want, a, s, d, den
        j = integer_of(ktext)
        want = number(next(), is_single(k))
        a = number(next(), .false.)
        s = number(next(), .false.)
        r = .false.
        if (j < 0 .or. j >= entry_n_out(k)) return
        d = abs(out(j + 1) - want)
        den = a * abs(want) + s
        if (den > 0.0_c_double) d = d / den
        r = d <= tol
    end function output_ok

    function si_to_ip(dim, v) result(w)
        character, intent(in) :: dim
        real(c_double), intent(in) :: v
        real(c_double) :: w
        real(c_double), parameter :: pound = 0.45359237_c_double, foot = 0.3048_c_double
        real(c_double), parameter :: inch = 0.0254_c_double, g0 = 9.80665_c_double
        select case (dim)
        case ("T")
            w = v * 9.0_c_double / 5.0_c_double + 32.0_c_double
        case ("P")
            w = v / (pound * g0 / (inch * inch))
        case ("V")
            w = v * pound / (foot * foot * foot)
        case ("D")
            w = v * (foot * foot * foot) / pound
        case default
            w = v
        end select
    end function si_to_ip

    function check(kd, k) result(r)
        character, intent(in) :: kd
        integer, intent(in) :: k
        logical :: r
        real(c_double) :: out(8), tol
        integer(c_int32_t) :: code
        code = run(k, out)
        r = .false.
        if (kd == "E") then
            r = code == int(number(next(), .false.), c_int32_t)
            return
        end if
        tol = number(next(), .false.)
        if (code /= 0) return
        select case (kd)
        case ("V")
            r = check_values(k, out, tol)
        case ("I")
            r = check_inverse(k, out, tol)
        case default
            r = check_units(k, out, tol)
        end select
    end function check

    function check_values(k, out, tol) result(r)
        integer, intent(in) :: k
        real(c_double), intent(in) :: out(8), tol
        logical :: r
        integer :: cnt
        r = .true.
        do cnt = integer_of(next()), 1, -1
            if (.not. output_ok(k, out, next(), tol)) r = .false.
        end do
    end function check_values

    function check_inverse(k, out, tol) result(r)
        integer, intent(in) :: k
        real(c_double), intent(in) :: out(8), tol
        logical :: r
        real(c_double) :: other(8), inp(8)
        character(len=64) :: t
        integer :: via, j
        r = .false.
        via = find(trim(next()), trim(entry_unit(k)), trim(entry_prec(k)))
        if (via == 0) return
        inp = 0.0_c_double
        do j = 1, entry_n_in(via)
            t = next()
            if (t(1:1) == "@") then
                inp(j) = out(iand(integer_of(t(2:)), 7) + 1)
            else
                inp(j) = number(t, .false.)
            end if
        end do
        if (call_entry(via, inp, other) /= 0) return
        t = next()
        if (trim(t) == "R") then
            r = abs(out(1) * other(1) - 1.0_c_double) <= tol
        else
            r = output_ok(via, other, trim(t), tol)
        end if
    end function check_inverse

    function check_units(k, out, tol) result(r)
        integer, intent(in) :: k
        real(c_double), intent(in) :: out(8), tol
        logical :: r
        real(c_double) :: other(8), c, d, err
        character(len=64) :: t
        integer :: via, j
        r = .false.
        via = find(trim(entry_name(k)), "ip", trim(entry_prec(k)))
        if (via == 0) return
        if (run(via, other) /= 0) return
        t = next()
        if (len_trim(t) /= entry_n_out(k)) return
        r = .true.
        do j = 1, entry_n_out(k)
            c = si_to_ip(t(j:j), out(j))
            d = abs(c - other(j))
            err = d
            if (t(j:j) == "T") then
                err = d * 5.0_c_double / 9.0_c_double
            else if (c /= 0.0_c_double) then
                err = d / abs(c)
            end if
            if (.not. (err <= tol)) r = .false.
        end do
    end function check_units

end program replay
