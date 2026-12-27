! Fortran 2008 bulk calls with optional statistics over the C library (SI units). Written by hand
! over capi/generated/ricemath_psychro.h. The statistics are calculated in the C library.
! A function returns the status code of the C library: 0 is success. A failed row has NaN in
! out and a status that is not zero; it is counted and left out of the statistics. The group
! numbers are 0, 1, ... for each row of the whole file; first_row is the row of the first lane.
module ricemath_psychro_bulk
    use, intrinsic :: iso_c_binding
    implicit none
    private
    public :: rm_summary, rm_batch_stats, psychro_stats
    public :: psychro_stats_init, psychro_stats_merge, psychro_stats_summary
    public :: psychro_bulk_moist_air_enthalpy_si
    public :: psychro_bulk_t_dry_bulb_from_enthalpy_and_hum_ratio_si
    public :: psychro_bulk_dry_air_density_si
    public :: psychro_bulk_hum_ratio_from_vap_pres_si
    public :: psychro_bulk_moist_air_volume_si
    public :: psychro_bulk_moist_air_density_si

    type, bind(C) :: rm_summary
        integer(c_int64_t) :: count, failed
        real(c_double) :: mean, std_dev, min
        integer(c_int64_t) :: min_row
        real(c_double) :: max
        integer(c_int64_t) :: max_row
        integer(c_int64_t) :: state(10)
    end type rm_summary

    type, bind(C) :: rm_batch_stats
        integer(c_size_t) :: size
        integer(c_int32_t) :: flags, n_limits
        type(rm_summary) :: summary
        real(c_double) :: limit(8)
        integer(c_int64_t) :: below(8), at_or_above(8)
        integer(c_size_t) :: bins
        real(c_double) :: low, high
        type(c_ptr) :: counts
        integer(c_int64_t) :: hist_below, hist_above
        integer(c_size_t) :: n_groups
        type(c_ptr) :: group_ids
        integer(c_size_t) :: n_group_ids
        type(c_ptr) :: groups
    end type rm_batch_stats

    !> Named fields: raw%summary (count, failed, mean, std_dev, min, min_row, max, max_row),
    !> raw%limit, raw%below, raw%at_or_above, counts (histogram), raw%hist_below,
    !> raw%hist_above and groups (one summary for each group).
    type :: psychro_stats
        type(rm_batch_stats) :: raw
        integer(c_int64_t), allocatable :: counts(:)
        type(rm_summary), allocatable :: groups(:)
        integer(c_int32_t), allocatable :: ids(:)
    end type psychro_stats

    interface
        function c_stats_init(stats, size) bind(C, name="rm_psychro_stats_init") result(code)
            import :: rm_batch_stats, c_size_t, c_int32_t
            type(rm_batch_stats), intent(out) :: stats
            integer(c_size_t), value :: size
            integer(c_int32_t) :: code
        end function
        function c_stats_merge(dst, src) bind(C, name="rm_psychro_stats_merge") result(code)
            import :: rm_batch_stats, c_int32_t
            type(rm_batch_stats), intent(inout) :: dst
            type(rm_batch_stats), intent(in) :: src
            integer(c_int32_t) :: code
        end function
        function c_moist_air_enthalpy(count, t_dry_bulb, hum_ratio, out, status, first_row, stats) &
            bind(C, name="rm_psychro_moist_air_enthalpy_si_batch_stats") result(code)
            import :: c_size_t, c_ptr, c_int64_t, c_int32_t
            integer(c_size_t), value :: count
            type(c_ptr), value :: t_dry_bulb, hum_ratio, out, status, stats
            integer(c_int64_t), value :: first_row
            integer(c_int32_t) :: code
        end function
        function c_t_dry_bulb_from_enthalpy_and_hum_ratio(count, enthalpy, hum_ratio, out, status, first_row, stats) &
            bind(C, name="rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_batch_stats") result(code)
            import :: c_size_t, c_ptr, c_int64_t, c_int32_t
            integer(c_size_t), value :: count
            type(c_ptr), value :: enthalpy, hum_ratio, out, status, stats
            integer(c_int64_t), value :: first_row
            integer(c_int32_t) :: code
        end function
        function c_dry_air_density(count, t_dry_bulb, pressure, out, status, first_row, stats) &
            bind(C, name="rm_psychro_dry_air_density_si_batch_stats") result(code)
            import :: c_size_t, c_ptr, c_int64_t, c_int32_t
            integer(c_size_t), value :: count
            type(c_ptr), value :: t_dry_bulb, pressure, out, status, stats
            integer(c_int64_t), value :: first_row
            integer(c_int32_t) :: code
        end function
        function c_hum_ratio_from_vap_pres(count, vap_pres, pressure, out, status, first_row, stats) &
            bind(C, name="rm_psychro_hum_ratio_from_vap_pres_si_batch_stats") result(code)
            import :: c_size_t, c_ptr, c_int64_t, c_int32_t
            integer(c_size_t), value :: count
            type(c_ptr), value :: vap_pres, pressure, out, status, stats
            integer(c_int64_t), value :: first_row
            integer(c_int32_t) :: code
        end function
        function c_moist_air_volume(count, t_dry_bulb, hum_ratio, pressure, out, status, first_row, stats) &
            bind(C, name="rm_psychro_moist_air_volume_si_batch_stats") result(code)
            import :: c_size_t, c_ptr, c_int64_t, c_int32_t
            integer(c_size_t), value :: count
            type(c_ptr), value :: t_dry_bulb, hum_ratio, pressure, out, status, stats
            integer(c_int64_t), value :: first_row
            integer(c_int32_t) :: code
        end function
        function c_moist_air_density(count, t_dry_bulb, hum_ratio, pressure, out, status, first_row, stats) &
            bind(C, name="rm_psychro_moist_air_density_si_batch_stats") result(code)
            import :: c_size_t, c_ptr, c_int64_t, c_int32_t
            integer(c_size_t), value :: count
            type(c_ptr), value :: t_dry_bulb, hum_ratio, pressure, out, status, stats
            integer(c_int64_t), value :: first_row
            integer(c_int32_t) :: code
        end function
    end interface

contains

    !> Makes a statistics object; every part is optional. summary asks for the summary,
    !> limits for counts below and at or above each limit (at most 8), low, high and bins for a
    !> histogram (at most 256 bins), group_ids (0 based, one for each row of the whole file)
    !> and n_groups (at most 64) for a summary of each group. Returns a code of the C library.
    function psychro_stats_init(stats, summary, limits, low, high, bins, group_ids, n_groups) &
        result(code)
        type(psychro_stats), intent(out) :: stats
        logical, intent(in), optional :: summary
        real(c_double), intent(in), optional :: limits(:), low, high
        integer, intent(in), optional :: bins, n_groups
        integer(c_int32_t), intent(in), optional :: group_ids(:)
        integer(c_int32_t) :: code
        code = c_stats_init(stats%raw, int(storage_size(stats%raw) / 8, c_size_t))
        if (code /= 0) return
        if (present(summary)) then
            if (summary) stats%raw%flags = ior(stats%raw%flags, 1_c_int32_t)
        end if
        if (present(limits)) then
            if (size(limits) > 8) then
                code = 11; return
            end if
            stats%raw%n_limits = int(size(limits), c_int32_t)
            stats%raw%limit(1:size(limits)) = limits
            if (size(limits) > 0) stats%raw%flags = ior(stats%raw%flags, 2_c_int32_t)
        end if
        if (present(bins)) then
            if (.not. (present(low) .and. present(high)) .or. bins < 1 .or. bins > 256) then
                code = 11; return
            end if
            stats%raw%bins = int(bins, c_size_t)
            stats%raw%low = low
            stats%raw%high = high
            allocate (stats%counts(bins)); stats%counts = 0
            stats%raw%flags = ior(stats%raw%flags, 4_c_int32_t)
        end if
        if (present(n_groups)) then
            if (n_groups < 1 .or. n_groups > 64) then
                code = 11; return
            end if
            allocate (stats%groups(n_groups)); stats%groups = stats%raw%summary
            stats%raw%n_groups = int(n_groups, c_size_t)
            if (present(group_ids)) stats%ids = group_ids
            stats%raw%flags = ior(stats%raw%flags, 8_c_int32_t)
        end if
    end function psychro_stats_init

    !> Adds src to dst as if both parts were one call. Returns 11 when the options differ.
    function psychro_stats_merge(dst, src) result(code)
        type(psychro_stats), intent(inout), target :: dst
        type(psychro_stats), intent(in), target :: src
        integer(c_int32_t) :: code
        type(rm_batch_stats) :: s
        s = src%raw
        call point_at(dst); call point_src(src, s)
        code = c_stats_merge(dst%raw, s)
    end function psychro_stats_merge

    !> The summary of group k (1 based), or of all rows with k = 0.
    function psychro_stats_summary(stats, k) result(s)
        type(psychro_stats), intent(in) :: stats
        integer, intent(in) :: k
        type(rm_summary) :: s
        if (k == 0) then
            s = stats%raw%summary
        else
            s = stats%groups(k)
        end if
    end function psychro_stats_summary

    subroutine point_at(x)
        type(psychro_stats), intent(inout), target :: x
        if (allocated(x%counts)) x%raw%counts = c_loc(x%counts)
        if (allocated(x%groups)) x%raw%groups = c_loc(x%groups)
    end subroutine point_at

    subroutine point_src(x, s)
        type(psychro_stats), intent(in), target :: x
        type(rm_batch_stats), intent(inout) :: s
        if (allocated(x%counts)) s%counts = c_loc(x%counts)
        if (allocated(x%groups)) s%groups = c_loc(x%groups)
    end subroutine point_src

    function link_stats(x) result(p)
        type(psychro_stats), intent(inout), target :: x
        type(c_ptr) :: p
        call point_at(x)
        if (allocated(x%ids)) then
            x%raw%group_ids = c_loc(x%ids)
            x%raw%n_group_ids = int(size(x%ids), c_size_t)
        end if
        p = c_loc(x%raw)
    end function link_stats

    function ptr_of(x) result(p)
        real(c_double), intent(in), target, contiguous :: x(:)
        type(c_ptr) :: p
        p = c_null_ptr
        if (size(x) > 0) p = c_loc(x)
    end function ptr_of

    function ptr_of_out(x) result(p)
        real(c_double), intent(in), target, contiguous :: x(:)
        type(c_ptr) :: p
        p = c_null_ptr
        if (size(x) > 0) p = c_loc(x)
    end function ptr_of_out

    function ptr_of_status(x) result(p)
        integer(c_int32_t), intent(in), target, contiguous :: x(:)
        type(c_ptr) :: p
        p = c_null_ptr
        if (size(x) > 0) p = c_loc(x)
    end function ptr_of_status

    function psychro_bulk_moist_air_enthalpy_si(t_dry_bulb, hum_ratio, out, status, stats, first_row) result(code)
        real(c_double), intent(in), target, contiguous :: t_dry_bulb(:)
        real(c_double), intent(in), target, contiguous :: hum_ratio(:)
        real(c_double), intent(out), target, contiguous, optional :: out(:)
        integer(c_int32_t), intent(out), target, contiguous, optional :: status(:)
        type(psychro_stats), intent(inout), target, optional :: stats
        integer(c_int64_t), intent(in), optional :: first_row
        integer(c_int32_t) :: code
        type(c_ptr) :: p(2), po, ps, pst
        integer(c_int64_t) :: row
        p(1) = ptr_of(t_dry_bulb)
        p(2) = ptr_of(hum_ratio)
        po = c_null_ptr; ps = c_null_ptr; pst = c_null_ptr; row = 0
        if (present(out)) po = ptr_of_out(out)
        if (present(status)) ps = ptr_of_status(status)
        if (present(first_row)) row = first_row
        if (present(stats)) pst = link_stats(stats)
        code = c_moist_air_enthalpy(int(size(t_dry_bulb), c_size_t), p(1), p(2), po, ps, row, pst)
    end function psychro_bulk_moist_air_enthalpy_si

    function psychro_bulk_t_dry_bulb_from_enthalpy_and_hum_ratio_si(enthalpy, hum_ratio, out, status, stats, first_row) result(code)
        real(c_double), intent(in), target, contiguous :: enthalpy(:)
        real(c_double), intent(in), target, contiguous :: hum_ratio(:)
        real(c_double), intent(out), target, contiguous, optional :: out(:)
        integer(c_int32_t), intent(out), target, contiguous, optional :: status(:)
        type(psychro_stats), intent(inout), target, optional :: stats
        integer(c_int64_t), intent(in), optional :: first_row
        integer(c_int32_t) :: code
        type(c_ptr) :: p(2), po, ps, pst
        integer(c_int64_t) :: row
        p(1) = ptr_of(enthalpy)
        p(2) = ptr_of(hum_ratio)
        po = c_null_ptr; ps = c_null_ptr; pst = c_null_ptr; row = 0
        if (present(out)) po = ptr_of_out(out)
        if (present(status)) ps = ptr_of_status(status)
        if (present(first_row)) row = first_row
        if (present(stats)) pst = link_stats(stats)
        code = c_t_dry_bulb_from_enthalpy_and_hum_ratio(int(size(enthalpy), c_size_t), p(1), p(2), po, ps, row, pst)
    end function psychro_bulk_t_dry_bulb_from_enthalpy_and_hum_ratio_si

    function psychro_bulk_dry_air_density_si(t_dry_bulb, pressure, out, status, stats, first_row) result(code)
        real(c_double), intent(in), target, contiguous :: t_dry_bulb(:)
        real(c_double), intent(in), target, contiguous :: pressure(:)
        real(c_double), intent(out), target, contiguous, optional :: out(:)
        integer(c_int32_t), intent(out), target, contiguous, optional :: status(:)
        type(psychro_stats), intent(inout), target, optional :: stats
        integer(c_int64_t), intent(in), optional :: first_row
        integer(c_int32_t) :: code
        type(c_ptr) :: p(2), po, ps, pst
        integer(c_int64_t) :: row
        p(1) = ptr_of(t_dry_bulb)
        p(2) = ptr_of(pressure)
        po = c_null_ptr; ps = c_null_ptr; pst = c_null_ptr; row = 0
        if (present(out)) po = ptr_of_out(out)
        if (present(status)) ps = ptr_of_status(status)
        if (present(first_row)) row = first_row
        if (present(stats)) pst = link_stats(stats)
        code = c_dry_air_density(int(size(t_dry_bulb), c_size_t), p(1), p(2), po, ps, row, pst)
    end function psychro_bulk_dry_air_density_si

    function psychro_bulk_hum_ratio_from_vap_pres_si(vap_pres, pressure, out, status, stats, first_row) result(code)
        real(c_double), intent(in), target, contiguous :: vap_pres(:)
        real(c_double), intent(in), target, contiguous :: pressure(:)
        real(c_double), intent(out), target, contiguous, optional :: out(:)
        integer(c_int32_t), intent(out), target, contiguous, optional :: status(:)
        type(psychro_stats), intent(inout), target, optional :: stats
        integer(c_int64_t), intent(in), optional :: first_row
        integer(c_int32_t) :: code
        type(c_ptr) :: p(2), po, ps, pst
        integer(c_int64_t) :: row
        p(1) = ptr_of(vap_pres)
        p(2) = ptr_of(pressure)
        po = c_null_ptr; ps = c_null_ptr; pst = c_null_ptr; row = 0
        if (present(out)) po = ptr_of_out(out)
        if (present(status)) ps = ptr_of_status(status)
        if (present(first_row)) row = first_row
        if (present(stats)) pst = link_stats(stats)
        code = c_hum_ratio_from_vap_pres(int(size(vap_pres), c_size_t), p(1), p(2), po, ps, row, pst)
    end function psychro_bulk_hum_ratio_from_vap_pres_si

    function psychro_bulk_moist_air_volume_si(t_dry_bulb, hum_ratio, pressure, out, status, stats, first_row) result(code)
        real(c_double), intent(in), target, contiguous :: t_dry_bulb(:)
        real(c_double), intent(in), target, contiguous :: hum_ratio(:)
        real(c_double), intent(in), target, contiguous :: pressure(:)
        real(c_double), intent(out), target, contiguous, optional :: out(:)
        integer(c_int32_t), intent(out), target, contiguous, optional :: status(:)
        type(psychro_stats), intent(inout), target, optional :: stats
        integer(c_int64_t), intent(in), optional :: first_row
        integer(c_int32_t) :: code
        type(c_ptr) :: p(3), po, ps, pst
        integer(c_int64_t) :: row
        p(1) = ptr_of(t_dry_bulb)
        p(2) = ptr_of(hum_ratio)
        p(3) = ptr_of(pressure)
        po = c_null_ptr; ps = c_null_ptr; pst = c_null_ptr; row = 0
        if (present(out)) po = ptr_of_out(out)
        if (present(status)) ps = ptr_of_status(status)
        if (present(first_row)) row = first_row
        if (present(stats)) pst = link_stats(stats)
        code = c_moist_air_volume(int(size(t_dry_bulb), c_size_t), p(1), p(2), p(3), po, ps, row, pst)
    end function psychro_bulk_moist_air_volume_si

    function psychro_bulk_moist_air_density_si(t_dry_bulb, hum_ratio, pressure, out, status, stats, first_row) result(code)
        real(c_double), intent(in), target, contiguous :: t_dry_bulb(:)
        real(c_double), intent(in), target, contiguous :: hum_ratio(:)
        real(c_double), intent(in), target, contiguous :: pressure(:)
        real(c_double), intent(out), target, contiguous, optional :: out(:)
        integer(c_int32_t), intent(out), target, contiguous, optional :: status(:)
        type(psychro_stats), intent(inout), target, optional :: stats
        integer(c_int64_t), intent(in), optional :: first_row
        integer(c_int32_t) :: code
        type(c_ptr) :: p(3), po, ps, pst
        integer(c_int64_t) :: row
        p(1) = ptr_of(t_dry_bulb)
        p(2) = ptr_of(hum_ratio)
        p(3) = ptr_of(pressure)
        po = c_null_ptr; ps = c_null_ptr; pst = c_null_ptr; row = 0
        if (present(out)) po = ptr_of_out(out)
        if (present(status)) ps = ptr_of_status(status)
        if (present(first_row)) row = first_row
        if (present(stats)) pst = link_stats(stats)
        code = c_moist_air_density(int(size(t_dry_bulb), c_size_t), p(1), p(2), p(3), po, ps, row, pst)
    end function psychro_bulk_moist_air_density_si

end module ricemath_psychro_bulk
