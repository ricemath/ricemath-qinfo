! Replays every row of tests/fixtures/values.tsv through the Fortran binding.
! The path of the fixture file is the first command line argument.
program replay
  use, intrinsic :: iso_c_binding
  use ricemath_qinfo
  implicit none

  integer, parameter :: dp = c_double
  integer, parameter :: linelen = 400000
  real(dp), parameter :: eps = 2.0_dp**(-52)
  character(len=linelen) :: line
  character(len=:), allocatable :: path
  character(len=300) :: arg
  character(len=linelen) :: f(12)
  integer :: unit, ios, rows, errrows, bad, nf
  logical :: seen_header
  real(dp), allocatable :: args(:), o(:), y(:)
  integer, allocatable :: ints(:)
  integer(c_int32_t) :: status
  real(dp) :: scale, k, diff

  call get_command_argument(1, arg)
  path = trim(arg)
  open (newunit=unit, file=path, status="old", action="read", iostat=ios)
  if (ios /= 0) then
    print "(a)", "cannot open fixture file"
    error stop 2
  end if
  rows = 0
  errrows = 0
  bad = 0
  seen_header = .false.
  do
    read (unit, "(a)", iostat=ios) line
    if (ios /= 0) exit
    if (line(1:1) == "#") cycle
    if (.not. seen_header) then
      seen_header = .true.
      cycle
    end if
    call split(line, achar(9), f, nf)
    ! columns: function variant case ints args error o scale k x
    call numbers(f(4), ints_out=ints)
    call numbers(f(5), real_out=args)
    call numbers(f(7), real_out=o)
    scale = 0
    k = 0
    if (trim(f(8)) /= "-") scale = num(f(8))
    if (trim(f(9)) /= "-") k = num(f(9))
    call compute(trim(f(1)), trim(f(2)), ints, args, y, status)
    rows = rows + 1
    if (trim(f(6)) /= "-") then
      errrows = errrows + 1
      if (index(f(6), "InvalidInput") == 1) then
        if (qinfo_error_kind(status) /= RM_QINFO_INVALID_INPUT) call fail("expected invalid_input")
      else if (trim(f(6)) == "NoValue") then
        if (qinfo_error_kind(status) /= RM_QINFO_NO_VALUE) call fail("expected no_value")
      else
        call fail("unknown error column")
      end if
    else if (status /= 0) then
      call fail("expected a value, got status " // itoa(int(status)))
    else
      if (trim(f(1)) == "kraus_from_choi") then
        ! the fixture holds the count, then the rebuilt Choi matrix; the count is checked
        if (abs(y(1) - o(1)) > 0.5_dp) call fail("operator count differs")
      else if (trim(f(1)) == "hermitian_eigen") then
        ! the fixture holds the eigenvalues; the vectors have no unique phase
        if (size(y) < size(o)) call fail("too few values")
        diff = maxval(abs(y(1:size(o)) - o))
        if (.not. (diff <= k * eps * scale)) call fail("eigenvalues differ " // rtoa(diff))
      else
        if (size(y) /= size(o)) then
          call fail("length differs")
        else if (size(y) > 0) then
          diff = maxval(abs(y - o))
          if (.not. (diff <= k * eps * scale)) call fail("value differs " // rtoa(diff))
        end if
      end if
    end if
  end do
  close (unit)
  print "(a,i0,a,i0,a,i0,a)", "replayed ", rows, " rows (", errrows, " error rows), ", bad, " failures"
  if (rows /= 505 .or. errrows /= 94) then
    print "(a)", "unexpected row counts"
    error stop 1
  end if
  if (bad > 0) error stop 1

contains

  subroutine fail(msg)
    character(len=*), intent(in) :: msg
    bad = bad + 1
    if (bad <= 20) print "(a)", trim(f(1)) // " " // trim(f(2)) // " " // trim(f(3)) // ": " // msg
  end subroutine fail

  function itoa(n) result(s)
    integer, intent(in) :: n
    character(len=:), allocatable :: s
    character(len=32) :: t
    write (t, "(i0)") n
    s = trim(t)
  end function itoa

  function rtoa(x) result(s)
    real(dp), intent(in) :: x
    character(len=:), allocatable :: s
    character(len=32) :: t
    write (t, "(es12.4)") x
    s = trim(t)
  end function rtoa

  function num(s) result(x)
    character(len=*), intent(in) :: s
    real(dp) :: x
    integer :: ios
    read (s, *, iostat=ios) x
    if (ios /= 0) then
      write (*, "(a)") "bad number: " // trim(s)
      error stop 2
    end if
  end function num

  subroutine split(s, sep, parts, n)
    character(len=*), intent(in) :: s
    character(len=1), intent(in) :: sep
    character(len=*), intent(inout) :: parts(:)
    integer, intent(out) :: n
    integer :: start, p, last
    last = len_trim(s)
    n = 0
    start = 1
    do
      p = index(s(start:last), sep)
      n = n + 1
      if (p == 0) then
        parts(n) = s(start:last)
        exit
      end if
      parts(n) = s(start:start + p - 2)
      start = start + p
      if (n == size(parts)) exit
    end do
  end subroutine split

  ! Reads a ';' list. "-" is an empty list.
  subroutine numbers(s, int_out, ints_out, real_out)
    character(len=*), intent(in) :: s
    integer, intent(out), optional :: int_out
    integer, allocatable, intent(out), optional :: ints_out(:)
    real(dp), allocatable, intent(out), optional :: real_out(:)
    character(len=len(s)) :: t
    integer :: n, j
    real(dp), allocatable :: v(:)
    t = s
    if (present(int_out)) int_out = 0
    if (trim(t) == "-") then
      n = 0
    else
      n = 1
      do j = 1, len_trim(t)
        if (t(j:j) == ";") then
          n = n + 1
          t(j:j) = ","
        end if
      end do
    end if
    allocate (v(n))
    if (n > 0) read (t, *) v
    if (present(ints_out)) then
      allocate (ints_out(n))
      ints_out = nint(v)
    end if
    if (present(real_out)) then
      allocate (real_out(n))
      real_out = v
    end if
  end subroutine numbers

  function cz(a) result(z)
    real(dp), intent(in) :: a(:)
    complex(dp), allocatable :: z(:)
    integer :: j
    allocate (z(size(a) / 2))
    do j = 1, size(z)
      z(j) = cmplx(a(2 * j - 1), a(2 * j), dp)
    end do
  end function cz

  function flat(z) result(a)
    complex(dp), intent(in) :: z(:)
    real(dp), allocatable :: a(:)
    integer :: j
    allocate (a(2 * size(z)))
    do j = 1, size(z)
      a(2 * j - 1) = real(z(j), dp)
      a(2 * j) = aimag(z(j))
    end do
  end function flat

  function sub(v) result(s)
    character(len=*), intent(in) :: v
    integer(c_int32_t) :: s
    s = merge(RM_QINFO_SUBSYSTEM_A, RM_QINFO_SUBSYSTEM_B, v == "A")
  end function sub

  ! Calls the function of the row. y is the flat result, in the order of the fixture.
  subroutine compute(fn, variant, ints, args, y, status)
    character(len=*), intent(in) :: fn, variant
    integer, intent(in) :: ints(:)
    real(dp), intent(in) :: args(:)
    real(dp), allocatable, intent(out) :: y(:)
    integer(c_int32_t), intent(out) :: status
    integer(c_size_t) :: d, da, db, n, cnt
    complex(dp), allocatable :: a(:), b(:), out(:), work(:)
    real(dp), allocatable :: rout(:)
    real(dp) :: res, v3(3)
    integer(c_int32_t), allocatable :: ps(:)
    integer :: j, na
    type(c_ptr) :: nul

    nul = c_null_ptr
    na = size(args)
    d = 0
    if (size(ints) >= 1) d = int(ints(1), c_size_t)
    allocate (y(0), a(0), b(0))
    select case (fn)
    case ("hermitian_eigenvalues")
      a = cz(args); allocate (rout(d), work(d * d))
      status = rm_qinfo_hermitian_eigenvalues(d, a, size(a, kind=c_size_t), rout, d, work, d * d, nul)
      y = rout
    case ("hermitian_eigen")
      a = cz(args); allocate (rout(d), out(d * d), work(d * d))
      status = rm_qinfo_hermitian_eigen(d, a, size(a, kind=c_size_t), rout, d, out, d * d, work, d * d, nul)
      y = rout
    case ("psd_sqrt")
      a = cz(args); allocate (out(d * d), work(2 * d * d))
      status = rm_qinfo_psd_sqrt(d, a, size(a, kind=c_size_t), out, d * d, work, 2 * d * d, nul)
      y = flat(out)
    case ("density_from_ket")
      a = cz(args); allocate (out(d * d))
      status = rm_qinfo_density_from_ket(d, a, size(a, kind=c_size_t), out, d * d, nul)
      y = flat(out)
    case ("purity")
      a = cz(args)
      status = rm_qinfo_purity(d, a, size(a, kind=c_size_t), res, nul)
      y = [res]
    case ("kron")
      da = d; db = int(ints(2), c_size_t)
      n = 2 * da * da
      a = cz(args(1:n)); b = cz(args(n + 1:)); allocate (out(da * db * da * db))
      status = rm_qinfo_kron(da, a, size(a, kind=c_size_t), db, b, size(b, kind=c_size_t), &
                             out, size(out, kind=c_size_t), nul)
      y = flat(out)
    case ("partial_trace")
      da = d; db = int(ints(2), c_size_t)
      a = cz(args)
      if (variant == "A") then
        allocate (out(da * da))
      else
        allocate (out(db * db))
      end if
      status = rm_qinfo_partial_trace(da, db, sub(variant), a, size(a, kind=c_size_t), &
                                      out, size(out, kind=c_size_t), nul)
      y = flat(out)
    case ("partial_transpose")
      da = d; db = int(ints(2), c_size_t)
      a = cz(args); allocate (out(da * db * da * db))
      status = rm_qinfo_partial_transpose(da, db, sub(variant), a, size(a, kind=c_size_t), &
                                          out, size(out, kind=c_size_t), nul)
      y = flat(out)
    case ("negativity", "log_negativity")
      da = d; db = int(ints(2), c_size_t)
      a = cz(args); allocate (work(2 * da * db * da * db))
      if (fn == "negativity") then
        status = rm_qinfo_negativity(da, db, a, size(a, kind=c_size_t), work, size(work, kind=c_size_t), res, nul)
      else
        status = rm_qinfo_log_negativity(da, db, a, size(a, kind=c_size_t), work, size(work, kind=c_size_t), res, nul)
      end if
      y = [res]
    case ("shannon_entropy")
      status = rm_qinfo_shannon_entropy(args, size(args, kind=c_size_t), res, nul)
      y = [res]
    case ("von_neumann_entropy")
      a = cz(args); allocate (work(d * d))
      status = rm_qinfo_von_neumann_entropy(d, a, size(a, kind=c_size_t), work, d * d, res, nul)
      y = [res]
    case ("renyi_entropy")
      a = cz(args(2:)); allocate (work(d * d))
      status = rm_qinfo_renyi_entropy(d, args(1), a, size(a, kind=c_size_t), work, d * d, res, nul)
      y = [res]
    case ("relative_entropy", "fidelity", "trace_distance", "bures_distance")
      n = 2 * d * d
      a = cz(args(1:min(int(n), na))); b = cz(args(min(int(n), na) + 1:))
      select case (fn)
      case ("relative_entropy")
        allocate (work(3 * d * d))
        status = rm_qinfo_relative_entropy(d, a, size(a, kind=c_size_t), b, size(b, kind=c_size_t), &
                                           work, size(work, kind=c_size_t), res, nul)
      case ("fidelity")
        allocate (work(4 * d * d))
        status = rm_qinfo_fidelity(d, a, size(a, kind=c_size_t), b, size(b, kind=c_size_t), &
                                   work, size(work, kind=c_size_t), res, nul)
      case ("trace_distance")
        allocate (work(2 * d * d))
        status = rm_qinfo_trace_distance(d, a, size(a, kind=c_size_t), b, size(b, kind=c_size_t), &
                                         work, size(work, kind=c_size_t), res, nul)
      case default
        allocate (work(4 * d * d))
        status = rm_qinfo_bures_distance(d, a, size(a, kind=c_size_t), b, size(b, kind=c_size_t), &
                                         work, size(work, kind=c_size_t), res, nul)
      end select
      y = [res]
    case ("concurrence", "entanglement_of_formation")
      a = cz(args); allocate (work(64))
      if (fn == "concurrence") then
        status = rm_qinfo_concurrence(a, size(a, kind=c_size_t), work, 64_c_size_t, res, nul)
      else
        status = rm_qinfo_entanglement_of_formation(a, size(a, kind=c_size_t), work, 64_c_size_t, res, nul)
      end if
      y = [res]
    case ("bloch_vector")
      a = cz(args)
      status = rm_qinfo_bloch_vector(a, size(a, kind=c_size_t), v3, nul)
      y = v3
    case ("density_from_bloch")
      allocate (out(4))
      status = rm_qinfo_density_from_bloch(args, out, 4_c_size_t, nul)
      y = flat(out)
    case ("pauli_expectation")
      a = cz(args)
      if (variant == "-") then
        allocate (ps(0))
      else
        allocate (ps(len(variant)))
        do j = 1, len(variant)
          ps(j) = index("IXYZ", variant(j:j)) - 1
        end do
      end if
      status = rm_qinfo_pauli_expectation(ps, size(ps, kind=c_size_t), a, size(a, kind=c_size_t), res, nul)
      y = [res]
    case ("qubit_channel_kraus")
      allocate (out(16))
      status = rm_qinfo_qubit_channel_kraus(channel(variant), args(1), out, 16_c_size_t, cnt, nul)
      if (status == 0) then
        y = flat(out(1:4 * cnt))
      else
        y = flat(out(1:0))
      end if
    case ("apply_kraus")
      n = int(max(0, na - int(2 * d * d)))
      a = cz(args(1:n)); b = cz(args(n + 1:)); allocate (out(d * d), work(d * d))
      status = rm_qinfo_apply_kraus(d, a, size(a, kind=c_size_t), b, size(b, kind=c_size_t), &
                                    out, d * d, work, d * d, nul)
      y = flat(out)
    case ("depolarize")
      a = cz(args(2:)); allocate (out(d * d))
      status = rm_qinfo_depolarize(d, args(1), a, size(a, kind=c_size_t), out, d * d, nul)
      y = flat(out)
    case ("choi_from_kraus", "superoperator_from_kraus")
      a = cz(args); allocate (out(d**4))
      if (fn == "choi_from_kraus") then
        status = rm_qinfo_choi_from_kraus(d, a, size(a, kind=c_size_t), out, size(out, kind=c_size_t), nul)
      else
        status = rm_qinfo_superoperator_from_kraus(d, a, size(a, kind=c_size_t), out, size(out, kind=c_size_t), nul)
      end if
      y = flat(out)
    case ("ptm_from_kraus")
      a = cz(args)
      if (d < 8) then
        allocate (rout(2**(4 * d)), work(3 * 2**(2 * d)))
      else
        allocate (rout(1), work(3))
      end if
      status = rm_qinfo_ptm_from_kraus(d, a, size(a, kind=c_size_t), rout, size(rout, kind=c_size_t), &
                                       work, size(work, kind=c_size_t), nul)
      y = rout
    case ("kraus_from_choi")
      a = cz(args); allocate (out(d**4), work(2 * d**4))
      status = rm_qinfo_kraus_from_choi(d, a, size(a, kind=c_size_t), out, size(out, kind=c_size_t), &
                                        work, size(work, kind=c_size_t), cnt, nul)
      y = [real(cnt, dp)]
    case ("haar_state")
      allocate (out(d))
      status = rm_qinfo_haar_state(d, args, size(args, kind=c_size_t), out, d, nul)
      y = flat(out)
    case ("haar_unitary")
      allocate (out(d * d))
      status = rm_qinfo_haar_unitary(d, args, size(args, kind=c_size_t), out, d * d, nul)
      y = flat(out)
    case default
      print "(a)", "uncovered function " // fn
      error stop 3
    end select
    if (status /= 0) y = [real(dp) ::]
  end subroutine compute

  function channel(v) result(c)
    character(len=*), intent(in) :: v
    integer(c_int32_t) :: c
    select case (v)
    case ("BitFlip"); c = RM_QINFO_CHANNEL_BIT_FLIP
    case ("PhaseFlip"); c = RM_QINFO_CHANNEL_PHASE_FLIP
    case ("BitPhaseFlip"); c = RM_QINFO_CHANNEL_BIT_PHASE_FLIP
    case ("Depolarizing"); c = RM_QINFO_CHANNEL_DEPOLARIZING
    case ("AmplitudeDamping"); c = RM_QINFO_CHANNEL_AMPLITUDE_DAMPING
    case default; c = RM_QINFO_CHANNEL_PHASE_DAMPING
    end select
  end function channel
end program replay
