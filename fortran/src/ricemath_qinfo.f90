! Bindings of the C library of ricemath-qinfo (capi/include/ricemath_qinfo.h).
! Every function of the header is declared with bind(c). Complex arrays are Fortran
! complex(c_double) or complex(c_float) arrays; they have the layout of the C structs.
! Pass c_null_ptr as the last argument (detail) when you do not need error detail.
module ricemath_qinfo
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer(c_int32_t), parameter, public :: RM_QINFO_OK = 0
  integer(c_int32_t), parameter, public :: RM_QINFO_INVALID_INPUT = 1
  integer(c_int32_t), parameter, public :: RM_QINFO_NO_VALUE = 2
  integer(c_int32_t), parameter, public :: RM_QINFO_NULL_POINTER = 3
  integer(c_int32_t), parameter, public :: RM_QINFO_PANIC = 4
  integer(c_int32_t), parameter, public :: RM_QINFO_UNKNOWN_ERROR = 5
  integer(c_int32_t), parameter, public :: RM_QINFO_SUBSYSTEM_A = 0
  integer(c_int32_t), parameter, public :: RM_QINFO_SUBSYSTEM_B = 1
  integer(c_int32_t), parameter, public :: RM_QINFO_PAULI_I = 0
  integer(c_int32_t), parameter, public :: RM_QINFO_PAULI_X = 1
  integer(c_int32_t), parameter, public :: RM_QINFO_PAULI_Y = 2
  integer(c_int32_t), parameter, public :: RM_QINFO_PAULI_Z = 3
  integer(c_int32_t), parameter, public :: RM_QINFO_CHANNEL_BIT_FLIP = 0
  integer(c_int32_t), parameter, public :: RM_QINFO_CHANNEL_PHASE_FLIP = 1
  integer(c_int32_t), parameter, public :: RM_QINFO_CHANNEL_BIT_PHASE_FLIP = 2
  integer(c_int32_t), parameter, public :: RM_QINFO_CHANNEL_DEPOLARIZING = 3
  integer(c_int32_t), parameter, public :: RM_QINFO_CHANNEL_AMPLITUDE_DAMPING = 4
  integer(c_int32_t), parameter, public :: RM_QINFO_CHANNEL_PHASE_DAMPING = 5
  integer(c_size_t), parameter, public :: RM_QINFO_MAX_DIM = 64

  public :: qinfo_error_kind, qinfo_error_kind_name, qinfo_version

  public :: rm_qinfo_hermitian_eigenvalues
  public :: rm_qinfo_hermitian_eigenvalues_f32
  public :: rm_qinfo_hermitian_eigen
  public :: rm_qinfo_hermitian_eigen_f32
  public :: rm_qinfo_psd_sqrt
  public :: rm_qinfo_psd_sqrt_f32
  public :: rm_qinfo_density_from_ket
  public :: rm_qinfo_density_from_ket_f32
  public :: rm_qinfo_purity
  public :: rm_qinfo_purity_f32
  public :: rm_qinfo_kron
  public :: rm_qinfo_kron_f32
  public :: rm_qinfo_partial_trace
  public :: rm_qinfo_partial_trace_f32
  public :: rm_qinfo_partial_transpose
  public :: rm_qinfo_partial_transpose_f32
  public :: rm_qinfo_negativity
  public :: rm_qinfo_negativity_f32
  public :: rm_qinfo_log_negativity
  public :: rm_qinfo_log_negativity_f32
  public :: rm_qinfo_shannon_entropy
  public :: rm_qinfo_shannon_entropy_f32
  public :: rm_qinfo_von_neumann_entropy
  public :: rm_qinfo_von_neumann_entropy_f32
  public :: rm_qinfo_renyi_entropy
  public :: rm_qinfo_renyi_entropy_f32
  public :: rm_qinfo_relative_entropy
  public :: rm_qinfo_relative_entropy_f32
  public :: rm_qinfo_fidelity
  public :: rm_qinfo_fidelity_f32
  public :: rm_qinfo_trace_distance
  public :: rm_qinfo_trace_distance_f32
  public :: rm_qinfo_bures_distance
  public :: rm_qinfo_bures_distance_f32
  public :: rm_qinfo_concurrence
  public :: rm_qinfo_concurrence_f32
  public :: rm_qinfo_entanglement_of_formation
  public :: rm_qinfo_entanglement_of_formation_f32
  public :: rm_qinfo_bloch_vector
  public :: rm_qinfo_bloch_vector_f32
  public :: rm_qinfo_density_from_bloch
  public :: rm_qinfo_density_from_bloch_f32
  public :: rm_qinfo_pauli_expectation
  public :: rm_qinfo_pauli_expectation_f32
  public :: rm_qinfo_qubit_channel_kraus
  public :: rm_qinfo_qubit_channel_kraus_f32
  public :: rm_qinfo_apply_kraus
  public :: rm_qinfo_apply_kraus_f32
  public :: rm_qinfo_depolarize
  public :: rm_qinfo_depolarize_f32
  public :: rm_qinfo_choi_from_kraus
  public :: rm_qinfo_choi_from_kraus_f32
  public :: rm_qinfo_superoperator_from_kraus
  public :: rm_qinfo_superoperator_from_kraus_f32
  public :: rm_qinfo_ptm_from_kraus
  public :: rm_qinfo_ptm_from_kraus_f32
  public :: rm_qinfo_kraus_from_choi
  public :: rm_qinfo_kraus_from_choi_f32
  public :: rm_qinfo_haar_state
  public :: rm_qinfo_haar_state_f32
  public :: rm_qinfo_haar_unitary
  public :: rm_qinfo_haar_unitary_f32
  public :: rm_qinfo_gell_mann_vector
  public :: rm_qinfo_gell_mann_vector_f32
  public :: rm_qinfo_density_from_gell_mann
  public :: rm_qinfo_density_from_gell_mann_f32
  public :: rm_qinfo_pauli_channel_kraus
  public :: rm_qinfo_pauli_channel_kraus_f32
  public :: rm_qinfo_generalized_amplitude_damping_kraus
  public :: rm_qinfo_generalized_amplitude_damping_kraus_f32
  public :: rm_qinfo_process_fidelity
  public :: rm_qinfo_process_fidelity_f32
  public :: rm_qinfo_average_gate_fidelity
  public :: rm_qinfo_average_gate_fidelity_f32
  public :: rm_qinfo_partial_trace_multi
  public :: rm_qinfo_partial_trace_multi_f32
  public :: rm_qinfo_permute_subsystems
  public :: rm_qinfo_permute_subsystems_f32
  public :: rm_qinfo_concurrence_pure
  public :: rm_qinfo_concurrence_pure_f32
  public :: rm_qinfo_i_concurrence
  public :: rm_qinfo_i_concurrence_f32
  public :: rm_qinfo_conditional_entropy
  public :: rm_qinfo_conditional_entropy_f32
  public :: rm_qinfo_mutual_information
  public :: rm_qinfo_mutual_information_f32
  public :: rm_qinfo_hilbert_schmidt_distance
  public :: rm_qinfo_hilbert_schmidt_distance_f32
  public :: rm_qinfo_jensen_shannon_divergence
  public :: rm_qinfo_jensen_shannon_divergence_f32
  public :: rm_qinfo_realign
  public :: rm_qinfo_realign_f32
  public :: rm_qinfo_ccnr_norm
  public :: rm_qinfo_ccnr_norm_f32
  public :: rm_qinfo_superoperator_from_choi
  public :: rm_qinfo_superoperator_from_choi_f32
  public :: rm_qinfo_choi_from_superoperator
  public :: rm_qinfo_choi_from_superoperator_f32
  public :: rm_qinfo_trace_preserving_defect
  public :: rm_qinfo_trace_preserving_defect_f32
  public :: rm_qinfo_unital_defect
  public :: rm_qinfo_unital_defect_f32
  public :: rm_qinfo_stinespring_from_kraus
  public :: rm_qinfo_stinespring_from_kraus_f32
  public :: rm_qinfo_kraus_from_stinespring
  public :: rm_qinfo_kraus_from_stinespring_f32
  public :: rm_qinfo_complementary_channel
  public :: rm_qinfo_complementary_channel_f32

  interface
    function rm_qinfo_hermitian_eigenvalues(d, a, a_len, values, values_len, work, work_len, detail) &
      bind(c, name="rm_qinfo_hermitian_eigenvalues")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_double), intent(inout) :: values(*)
      integer(c_size_t), value :: values_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_hermitian_eigenvalues
    end function rm_qinfo_hermitian_eigenvalues
    function rm_qinfo_hermitian_eigenvalues_f32(d, a, a_len, values, values_len, work, work_len, detail) &
      bind(c, name="rm_qinfo_hermitian_eigenvalues_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_float), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_float), intent(inout) :: values(*)
      integer(c_size_t), value :: values_len
      complex(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_hermitian_eigenvalues_f32
    end function rm_qinfo_hermitian_eigenvalues_f32
    function rm_qinfo_hermitian_eigen(d, a, a_len, values, values_len, vectors, vectors_len, work, work_len, detail) &
      bind(c, name="rm_qinfo_hermitian_eigen")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_double), intent(inout) :: values(*)
      integer(c_size_t), value :: values_len
      complex(c_double), intent(inout) :: vectors(*)
      integer(c_size_t), value :: vectors_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_hermitian_eigen
    end function rm_qinfo_hermitian_eigen
    function rm_qinfo_hermitian_eigen_f32(d, a, a_len, values, values_len, vectors, vectors_len, work, work_len, detail) &
      bind(c, name="rm_qinfo_hermitian_eigen_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_float), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      real(c_float), intent(inout) :: values(*)
      integer(c_size_t), value :: values_len
      complex(c_float), intent(inout) :: vectors(*)
      integer(c_size_t), value :: vectors_len
      complex(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_hermitian_eigen_f32
    end function rm_qinfo_hermitian_eigen_f32
    function rm_qinfo_psd_sqrt(d, a, a_len, out, out_len, work, work_len, detail) &
      bind(c, name="rm_qinfo_psd_sqrt")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_psd_sqrt
    end function rm_qinfo_psd_sqrt
    function rm_qinfo_psd_sqrt_f32(d, a, a_len, out, out_len, work, work_len, detail) &
      bind(c, name="rm_qinfo_psd_sqrt_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_float), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_psd_sqrt_f32
    end function rm_qinfo_psd_sqrt_f32
    function rm_qinfo_density_from_ket(d, ket, ket_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_density_from_ket")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: ket(*)
      integer(c_size_t), value :: ket_len
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_density_from_ket
    end function rm_qinfo_density_from_ket
    function rm_qinfo_density_from_ket_f32(d, ket, ket_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_density_from_ket_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_float), intent(in) :: ket(*)
      integer(c_size_t), value :: ket_len
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_density_from_ket_f32
    end function rm_qinfo_density_from_ket_f32
    function rm_qinfo_purity(d, rho, rho_len, result, detail) &
      bind(c, name="rm_qinfo_purity")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      real(c_double), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_purity
    end function rm_qinfo_purity
    function rm_qinfo_purity_f32(d, rho, rho_len, result, detail) &
      bind(c, name="rm_qinfo_purity_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      real(c_float), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_purity_f32
    end function rm_qinfo_purity_f32
    function rm_qinfo_kron(da, a, a_len, db, b, b_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_kron")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: da
      complex(c_double), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      integer(c_size_t), value :: db
      complex(c_double), intent(in) :: b(*)
      integer(c_size_t), value :: b_len
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_kron
    end function rm_qinfo_kron
    function rm_qinfo_kron_f32(da, a, a_len, db, b, b_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_kron_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: da
      complex(c_float), intent(in) :: a(*)
      integer(c_size_t), value :: a_len
      integer(c_size_t), value :: db
      complex(c_float), intent(in) :: b(*)
      integer(c_size_t), value :: b_len
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_kron_f32
    end function rm_qinfo_kron_f32
    function rm_qinfo_partial_trace(da, db, keep, rho, rho_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_partial_trace")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: da
      integer(c_size_t), value :: db
      integer(c_int32_t), value :: keep
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_partial_trace
    end function rm_qinfo_partial_trace
    function rm_qinfo_partial_trace_f32(da, db, keep, rho, rho_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_partial_trace_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: da
      integer(c_size_t), value :: db
      integer(c_int32_t), value :: keep
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_partial_trace_f32
    end function rm_qinfo_partial_trace_f32
    function rm_qinfo_partial_transpose(da, db, which, rho, rho_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_partial_transpose")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: da
      integer(c_size_t), value :: db
      integer(c_int32_t), value :: which
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_partial_transpose
    end function rm_qinfo_partial_transpose
    function rm_qinfo_partial_transpose_f32(da, db, which, rho, rho_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_partial_transpose_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: da
      integer(c_size_t), value :: db
      integer(c_int32_t), value :: which
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_partial_transpose_f32
    end function rm_qinfo_partial_transpose_f32
    function rm_qinfo_negativity(da, db, rho, rho_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_negativity")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: da
      integer(c_size_t), value :: db
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_negativity
    end function rm_qinfo_negativity
    function rm_qinfo_negativity_f32(da, db, rho, rho_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_negativity_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: da
      integer(c_size_t), value :: db
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_negativity_f32
    end function rm_qinfo_negativity_f32
    function rm_qinfo_log_negativity(da, db, rho, rho_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_log_negativity")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: da
      integer(c_size_t), value :: db
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_log_negativity
    end function rm_qinfo_log_negativity
    function rm_qinfo_log_negativity_f32(da, db, rho, rho_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_log_negativity_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: da
      integer(c_size_t), value :: db
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_log_negativity_f32
    end function rm_qinfo_log_negativity_f32
    function rm_qinfo_shannon_entropy(p, p_len, result, detail) &
      bind(c, name="rm_qinfo_shannon_entropy")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      real(c_double), intent(in) :: p(*)
      integer(c_size_t), value :: p_len
      real(c_double), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_shannon_entropy
    end function rm_qinfo_shannon_entropy
    function rm_qinfo_shannon_entropy_f32(p, p_len, result, detail) &
      bind(c, name="rm_qinfo_shannon_entropy_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      real(c_float), intent(in) :: p(*)
      integer(c_size_t), value :: p_len
      real(c_float), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_shannon_entropy_f32
    end function rm_qinfo_shannon_entropy_f32
    function rm_qinfo_von_neumann_entropy(d, rho, rho_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_von_neumann_entropy")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_von_neumann_entropy
    end function rm_qinfo_von_neumann_entropy
    function rm_qinfo_von_neumann_entropy_f32(d, rho, rho_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_von_neumann_entropy_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_von_neumann_entropy_f32
    end function rm_qinfo_von_neumann_entropy_f32
    function rm_qinfo_renyi_entropy(d, alpha, rho, rho_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_renyi_entropy")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      real(c_double), value :: alpha
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_renyi_entropy
    end function rm_qinfo_renyi_entropy
    function rm_qinfo_renyi_entropy_f32(d, alpha, rho, rho_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_renyi_entropy_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      real(c_float), value :: alpha
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_renyi_entropy_f32
    end function rm_qinfo_renyi_entropy_f32
    function rm_qinfo_relative_entropy(d, rho, rho_len, sigma, sigma_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_relative_entropy")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(in) :: sigma(*)
      integer(c_size_t), value :: sigma_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_relative_entropy
    end function rm_qinfo_relative_entropy
    function rm_qinfo_relative_entropy_f32(d, rho, rho_len, sigma, sigma_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_relative_entropy_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_float), intent(in) :: sigma(*)
      integer(c_size_t), value :: sigma_len
      complex(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_relative_entropy_f32
    end function rm_qinfo_relative_entropy_f32
    function rm_qinfo_fidelity(d, rho, rho_len, sigma, sigma_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_fidelity")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(in) :: sigma(*)
      integer(c_size_t), value :: sigma_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_fidelity
    end function rm_qinfo_fidelity
    function rm_qinfo_fidelity_f32(d, rho, rho_len, sigma, sigma_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_fidelity_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_float), intent(in) :: sigma(*)
      integer(c_size_t), value :: sigma_len
      complex(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_fidelity_f32
    end function rm_qinfo_fidelity_f32
    function rm_qinfo_trace_distance(d, rho, rho_len, sigma, sigma_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_trace_distance")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(in) :: sigma(*)
      integer(c_size_t), value :: sigma_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_trace_distance
    end function rm_qinfo_trace_distance
    function rm_qinfo_trace_distance_f32(d, rho, rho_len, sigma, sigma_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_trace_distance_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_float), intent(in) :: sigma(*)
      integer(c_size_t), value :: sigma_len
      complex(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_trace_distance_f32
    end function rm_qinfo_trace_distance_f32
    function rm_qinfo_bures_distance(d, rho, rho_len, sigma, sigma_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_bures_distance")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(in) :: sigma(*)
      integer(c_size_t), value :: sigma_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_bures_distance
    end function rm_qinfo_bures_distance
    function rm_qinfo_bures_distance_f32(d, rho, rho_len, sigma, sigma_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_bures_distance_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_float), intent(in) :: sigma(*)
      integer(c_size_t), value :: sigma_len
      complex(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_bures_distance_f32
    end function rm_qinfo_bures_distance_f32
    function rm_qinfo_concurrence(rho, rho_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_concurrence")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_concurrence
    end function rm_qinfo_concurrence
    function rm_qinfo_concurrence_f32(rho, rho_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_concurrence_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_concurrence_f32
    end function rm_qinfo_concurrence_f32
    function rm_qinfo_entanglement_of_formation(rho, rho_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_entanglement_of_formation")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_entanglement_of_formation
    end function rm_qinfo_entanglement_of_formation
    function rm_qinfo_entanglement_of_formation_f32(rho, rho_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_entanglement_of_formation_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_entanglement_of_formation_f32
    end function rm_qinfo_entanglement_of_formation_f32
    function rm_qinfo_bloch_vector(rho, rho_len, result, detail) &
      bind(c, name="rm_qinfo_bloch_vector")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      real(c_double), intent(inout) :: result(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_bloch_vector
    end function rm_qinfo_bloch_vector
    function rm_qinfo_bloch_vector_f32(rho, rho_len, result, detail) &
      bind(c, name="rm_qinfo_bloch_vector_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      real(c_float), intent(inout) :: result(*)
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_bloch_vector_f32
    end function rm_qinfo_bloch_vector_f32
    function rm_qinfo_density_from_bloch(r, out, out_len, detail) &
      bind(c, name="rm_qinfo_density_from_bloch")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      real(c_double), intent(in) :: r(*)
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_density_from_bloch
    end function rm_qinfo_density_from_bloch
    function rm_qinfo_density_from_bloch_f32(r, out, out_len, detail) &
      bind(c, name="rm_qinfo_density_from_bloch_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      real(c_float), intent(in) :: r(*)
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_density_from_bloch_f32
    end function rm_qinfo_density_from_bloch_f32
    function rm_qinfo_pauli_expectation(paulis, paulis_len, rho, rho_len, result, detail) &
      bind(c, name="rm_qinfo_pauli_expectation")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_int32_t), intent(in) :: paulis(*)
      integer(c_size_t), value :: paulis_len
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      real(c_double), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_pauli_expectation
    end function rm_qinfo_pauli_expectation
    function rm_qinfo_pauli_expectation_f32(paulis, paulis_len, rho, rho_len, result, detail) &
      bind(c, name="rm_qinfo_pauli_expectation_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_int32_t), intent(in) :: paulis(*)
      integer(c_size_t), value :: paulis_len
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      real(c_float), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_pauli_expectation_f32
    end function rm_qinfo_pauli_expectation_f32
    function rm_qinfo_qubit_channel_kraus(channel, p, out, out_len, count, detail) &
      bind(c, name="rm_qinfo_qubit_channel_kraus")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_int32_t), value :: channel
      real(c_double), value :: p
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(out) :: count
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_qubit_channel_kraus
    end function rm_qinfo_qubit_channel_kraus
    function rm_qinfo_qubit_channel_kraus_f32(channel, p, out, out_len, count, detail) &
      bind(c, name="rm_qinfo_qubit_channel_kraus_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_int32_t), value :: channel
      real(c_float), value :: p
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(out) :: count
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_qubit_channel_kraus_f32
    end function rm_qinfo_qubit_channel_kraus_f32
    function rm_qinfo_apply_kraus(d, kraus, kraus_len, rho, rho_len, out, out_len, work, work_len, detail) &
      bind(c, name="rm_qinfo_apply_kraus")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: kraus(*)
      integer(c_size_t), value :: kraus_len
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_apply_kraus
    end function rm_qinfo_apply_kraus
    function rm_qinfo_apply_kraus_f32(d, kraus, kraus_len, rho, rho_len, out, out_len, work, work_len, detail) &
      bind(c, name="rm_qinfo_apply_kraus_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_float), intent(in) :: kraus(*)
      integer(c_size_t), value :: kraus_len
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_apply_kraus_f32
    end function rm_qinfo_apply_kraus_f32
    function rm_qinfo_depolarize(d, p, rho, rho_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_depolarize")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      real(c_double), value :: p
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_depolarize
    end function rm_qinfo_depolarize
    function rm_qinfo_depolarize_f32(d, p, rho, rho_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_depolarize_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      real(c_float), value :: p
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_depolarize_f32
    end function rm_qinfo_depolarize_f32
    function rm_qinfo_choi_from_kraus(d, kraus, kraus_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_choi_from_kraus")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: kraus(*)
      integer(c_size_t), value :: kraus_len
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_choi_from_kraus
    end function rm_qinfo_choi_from_kraus
    function rm_qinfo_choi_from_kraus_f32(d, kraus, kraus_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_choi_from_kraus_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_float), intent(in) :: kraus(*)
      integer(c_size_t), value :: kraus_len
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_choi_from_kraus_f32
    end function rm_qinfo_choi_from_kraus_f32
    function rm_qinfo_superoperator_from_kraus(d, kraus, kraus_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_superoperator_from_kraus")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: kraus(*)
      integer(c_size_t), value :: kraus_len
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_superoperator_from_kraus
    end function rm_qinfo_superoperator_from_kraus
    function rm_qinfo_superoperator_from_kraus_f32(d, kraus, kraus_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_superoperator_from_kraus_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_float), intent(in) :: kraus(*)
      integer(c_size_t), value :: kraus_len
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_superoperator_from_kraus_f32
    end function rm_qinfo_superoperator_from_kraus_f32
    function rm_qinfo_ptm_from_kraus(n_qubits, kraus, kraus_len, out, out_len, work, work_len, detail) &
      bind(c, name="rm_qinfo_ptm_from_kraus")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: n_qubits
      complex(c_double), intent(in) :: kraus(*)
      integer(c_size_t), value :: kraus_len
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_ptm_from_kraus
    end function rm_qinfo_ptm_from_kraus
    function rm_qinfo_ptm_from_kraus_f32(n_qubits, kraus, kraus_len, out, out_len, work, work_len, detail) &
      bind(c, name="rm_qinfo_ptm_from_kraus_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: n_qubits
      complex(c_float), intent(in) :: kraus(*)
      integer(c_size_t), value :: kraus_len
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_ptm_from_kraus_f32
    end function rm_qinfo_ptm_from_kraus_f32
    function rm_qinfo_kraus_from_choi(d, choi, choi_len, out, out_len, work, work_len, count, detail) &
      bind(c, name="rm_qinfo_kraus_from_choi")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: choi(*)
      integer(c_size_t), value :: choi_len
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(out) :: count
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_kraus_from_choi
    end function rm_qinfo_kraus_from_choi
    function rm_qinfo_kraus_from_choi_f32(d, choi, choi_len, out, out_len, work, work_len, count, detail) &
      bind(c, name="rm_qinfo_kraus_from_choi_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_float), intent(in) :: choi(*)
      integer(c_size_t), value :: choi_len
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(out) :: count
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_kraus_from_choi_f32
    end function rm_qinfo_kraus_from_choi_f32
    function rm_qinfo_haar_state(d, normals, normals_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_haar_state")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      real(c_double), intent(in) :: normals(*)
      integer(c_size_t), value :: normals_len
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_haar_state
    end function rm_qinfo_haar_state
    function rm_qinfo_haar_state_f32(d, normals, normals_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_haar_state_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      real(c_float), intent(in) :: normals(*)
      integer(c_size_t), value :: normals_len
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_haar_state_f32
    end function rm_qinfo_haar_state_f32
    function rm_qinfo_haar_unitary(d, normals, normals_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_haar_unitary")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      real(c_double), intent(in) :: normals(*)
      integer(c_size_t), value :: normals_len
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_haar_unitary
    end function rm_qinfo_haar_unitary
    function rm_qinfo_haar_unitary_f32(d, normals, normals_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_haar_unitary_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      real(c_float), intent(in) :: normals(*)
      integer(c_size_t), value :: normals_len
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_haar_unitary_f32
    end function rm_qinfo_haar_unitary_f32
    function rm_qinfo_gell_mann_vector(d, rho, rho_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_gell_mann_vector")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      real(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_gell_mann_vector
    end function rm_qinfo_gell_mann_vector
    function rm_qinfo_gell_mann_vector_f32(d, rho, rho_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_gell_mann_vector_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      real(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_gell_mann_vector_f32
    end function rm_qinfo_gell_mann_vector_f32
    function rm_qinfo_density_from_gell_mann(d, r, r_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_density_from_gell_mann")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      real(c_double), intent(in) :: r(*)
      integer(c_size_t), value :: r_len
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_density_from_gell_mann
    end function rm_qinfo_density_from_gell_mann
    function rm_qinfo_density_from_gell_mann_f32(d, r, r_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_density_from_gell_mann_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      real(c_float), intent(in) :: r(*)
      integer(c_size_t), value :: r_len
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_density_from_gell_mann_f32
    end function rm_qinfo_density_from_gell_mann_f32
    function rm_qinfo_pauli_channel_kraus(px, py, pz, out, out_len, count, detail) &
      bind(c, name="rm_qinfo_pauli_channel_kraus")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      real(c_double), value :: px
      real(c_double), value :: py
      real(c_double), value :: pz
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(out) :: count
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_pauli_channel_kraus
    end function rm_qinfo_pauli_channel_kraus
    function rm_qinfo_pauli_channel_kraus_f32(px, py, pz, out, out_len, count, detail) &
      bind(c, name="rm_qinfo_pauli_channel_kraus_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      real(c_float), value :: px
      real(c_float), value :: py
      real(c_float), value :: pz
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(out) :: count
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_pauli_channel_kraus_f32
    end function rm_qinfo_pauli_channel_kraus_f32
    function rm_qinfo_generalized_amplitude_damping_kraus(gamma, p, out, out_len, count, detail) &
      bind(c, name="rm_qinfo_generalized_amplitude_damping_kraus")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      real(c_double), value :: gamma
      real(c_double), value :: p
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(out) :: count
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_generalized_amplitude_damping_kraus
    end function rm_qinfo_generalized_amplitude_damping_kraus
    function rm_qinfo_generalized_amplitude_damping_kraus_f32(gamma, p, out, out_len, count, detail) &
      bind(c, name="rm_qinfo_generalized_amplitude_damping_kraus_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      real(c_float), value :: gamma
      real(c_float), value :: p
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(out) :: count
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_generalized_amplitude_damping_kraus_f32
    end function rm_qinfo_generalized_amplitude_damping_kraus_f32
    function rm_qinfo_process_fidelity(d, kraus, kraus_len, target, target_len, result, detail) &
      bind(c, name="rm_qinfo_process_fidelity")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: kraus(*)
      integer(c_size_t), value :: kraus_len
      complex(c_double), intent(in) :: target(*)
      integer(c_size_t), value :: target_len
      real(c_double), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_process_fidelity
    end function rm_qinfo_process_fidelity
    function rm_qinfo_process_fidelity_f32(d, kraus, kraus_len, target, target_len, result, detail) &
      bind(c, name="rm_qinfo_process_fidelity_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_float), intent(in) :: kraus(*)
      integer(c_size_t), value :: kraus_len
      complex(c_float), intent(in) :: target(*)
      integer(c_size_t), value :: target_len
      real(c_float), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_process_fidelity_f32
    end function rm_qinfo_process_fidelity_f32
    function rm_qinfo_average_gate_fidelity(d, kraus, kraus_len, target, target_len, result, detail) &
      bind(c, name="rm_qinfo_average_gate_fidelity")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: kraus(*)
      integer(c_size_t), value :: kraus_len
      complex(c_double), intent(in) :: target(*)
      integer(c_size_t), value :: target_len
      real(c_double), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_average_gate_fidelity
    end function rm_qinfo_average_gate_fidelity
    function rm_qinfo_average_gate_fidelity_f32(d, kraus, kraus_len, target, target_len, result, detail) &
      bind(c, name="rm_qinfo_average_gate_fidelity_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_float), intent(in) :: kraus(*)
      integer(c_size_t), value :: kraus_len
      complex(c_float), intent(in) :: target(*)
      integer(c_size_t), value :: target_len
      real(c_float), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_average_gate_fidelity_f32
    end function rm_qinfo_average_gate_fidelity_f32
    function rm_qinfo_partial_trace_multi(dims, dims_len, keep, keep_len, rho, rho_len, out, out_len, count, detail) &
      bind(c, name="rm_qinfo_partial_trace_multi")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), intent(in) :: dims(*)
      integer(c_size_t), value :: dims_len
      integer(c_int32_t), intent(in) :: keep(*)
      integer(c_size_t), value :: keep_len
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(out) :: count
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_partial_trace_multi
    end function rm_qinfo_partial_trace_multi
    function rm_qinfo_partial_trace_multi_f32(dims, dims_len, keep, keep_len, rho, rho_len, out, out_len, count, detail) &
      bind(c, name="rm_qinfo_partial_trace_multi_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), intent(in) :: dims(*)
      integer(c_size_t), value :: dims_len
      integer(c_int32_t), intent(in) :: keep(*)
      integer(c_size_t), value :: keep_len
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(out) :: count
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_partial_trace_multi_f32
    end function rm_qinfo_partial_trace_multi_f32
    function rm_qinfo_permute_subsystems(dims, dims_len, perm, perm_len, rho, rho_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_permute_subsystems")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), intent(in) :: dims(*)
      integer(c_size_t), value :: dims_len
      integer(c_size_t), intent(in) :: perm(*)
      integer(c_size_t), value :: perm_len
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_permute_subsystems
    end function rm_qinfo_permute_subsystems
    function rm_qinfo_permute_subsystems_f32(dims, dims_len, perm, perm_len, rho, rho_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_permute_subsystems_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), intent(in) :: dims(*)
      integer(c_size_t), value :: dims_len
      integer(c_size_t), intent(in) :: perm(*)
      integer(c_size_t), value :: perm_len
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_permute_subsystems_f32
    end function rm_qinfo_permute_subsystems_f32
    function rm_qinfo_concurrence_pure(psi, psi_len, result, detail) &
      bind(c, name="rm_qinfo_concurrence_pure")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      complex(c_double), intent(in) :: psi(*)
      integer(c_size_t), value :: psi_len
      real(c_double), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_concurrence_pure
    end function rm_qinfo_concurrence_pure
    function rm_qinfo_concurrence_pure_f32(psi, psi_len, result, detail) &
      bind(c, name="rm_qinfo_concurrence_pure_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      complex(c_float), intent(in) :: psi(*)
      integer(c_size_t), value :: psi_len
      real(c_float), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_concurrence_pure_f32
    end function rm_qinfo_concurrence_pure_f32
    function rm_qinfo_i_concurrence(da, db, psi, psi_len, result, detail) &
      bind(c, name="rm_qinfo_i_concurrence")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: da
      integer(c_size_t), value :: db
      complex(c_double), intent(in) :: psi(*)
      integer(c_size_t), value :: psi_len
      real(c_double), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_i_concurrence
    end function rm_qinfo_i_concurrence
    function rm_qinfo_i_concurrence_f32(da, db, psi, psi_len, result, detail) &
      bind(c, name="rm_qinfo_i_concurrence_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: da
      integer(c_size_t), value :: db
      complex(c_float), intent(in) :: psi(*)
      integer(c_size_t), value :: psi_len
      real(c_float), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_i_concurrence_f32
    end function rm_qinfo_i_concurrence_f32
    function rm_qinfo_conditional_entropy(da, db, rho, rho_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_conditional_entropy")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: da
      integer(c_size_t), value :: db
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_conditional_entropy
    end function rm_qinfo_conditional_entropy
    function rm_qinfo_conditional_entropy_f32(da, db, rho, rho_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_conditional_entropy_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: da
      integer(c_size_t), value :: db
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_conditional_entropy_f32
    end function rm_qinfo_conditional_entropy_f32
    function rm_qinfo_mutual_information(da, db, rho, rho_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_mutual_information")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: da
      integer(c_size_t), value :: db
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_mutual_information
    end function rm_qinfo_mutual_information
    function rm_qinfo_mutual_information_f32(da, db, rho, rho_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_mutual_information_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: da
      integer(c_size_t), value :: db
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_mutual_information_f32
    end function rm_qinfo_mutual_information_f32
    function rm_qinfo_hilbert_schmidt_distance(d, rho, rho_len, sigma, sigma_len, result, detail) &
      bind(c, name="rm_qinfo_hilbert_schmidt_distance")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(in) :: sigma(*)
      integer(c_size_t), value :: sigma_len
      real(c_double), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_hilbert_schmidt_distance
    end function rm_qinfo_hilbert_schmidt_distance
    function rm_qinfo_hilbert_schmidt_distance_f32(d, rho, rho_len, sigma, sigma_len, result, detail) &
      bind(c, name="rm_qinfo_hilbert_schmidt_distance_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_float), intent(in) :: sigma(*)
      integer(c_size_t), value :: sigma_len
      real(c_float), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_hilbert_schmidt_distance_f32
    end function rm_qinfo_hilbert_schmidt_distance_f32
    function rm_qinfo_jensen_shannon_divergence(d, rho, rho_len, sigma, sigma_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_jensen_shannon_divergence")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(in) :: sigma(*)
      integer(c_size_t), value :: sigma_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_jensen_shannon_divergence
    end function rm_qinfo_jensen_shannon_divergence
    function rm_qinfo_jensen_shannon_divergence_f32(d, rho, rho_len, sigma, sigma_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_jensen_shannon_divergence_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_float), intent(in) :: sigma(*)
      integer(c_size_t), value :: sigma_len
      complex(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_jensen_shannon_divergence_f32
    end function rm_qinfo_jensen_shannon_divergence_f32
    function rm_qinfo_realign(da, db, rho, rho_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_realign")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: da
      integer(c_size_t), value :: db
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_realign
    end function rm_qinfo_realign
    function rm_qinfo_realign_f32(da, db, rho, rho_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_realign_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: da
      integer(c_size_t), value :: db
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_realign_f32
    end function rm_qinfo_realign_f32
    function rm_qinfo_ccnr_norm(da, db, rho, rho_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_ccnr_norm")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: da
      integer(c_size_t), value :: db
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_double), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_ccnr_norm
    end function rm_qinfo_ccnr_norm
    function rm_qinfo_ccnr_norm_f32(da, db, rho, rho_len, work, work_len, result, detail) &
      bind(c, name="rm_qinfo_ccnr_norm_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: da
      integer(c_size_t), value :: db
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      real(c_float), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_ccnr_norm_f32
    end function rm_qinfo_ccnr_norm_f32
    function rm_qinfo_superoperator_from_choi(d, choi, choi_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_superoperator_from_choi")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: choi(*)
      integer(c_size_t), value :: choi_len
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_superoperator_from_choi
    end function rm_qinfo_superoperator_from_choi
    function rm_qinfo_superoperator_from_choi_f32(d, choi, choi_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_superoperator_from_choi_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_float), intent(in) :: choi(*)
      integer(c_size_t), value :: choi_len
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_superoperator_from_choi_f32
    end function rm_qinfo_superoperator_from_choi_f32
    function rm_qinfo_choi_from_superoperator(d, superop, superop_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_choi_from_superoperator")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: superop(*)
      integer(c_size_t), value :: superop_len
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_choi_from_superoperator
    end function rm_qinfo_choi_from_superoperator
    function rm_qinfo_choi_from_superoperator_f32(d, superop, superop_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_choi_from_superoperator_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_float), intent(in) :: superop(*)
      integer(c_size_t), value :: superop_len
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_choi_from_superoperator_f32
    end function rm_qinfo_choi_from_superoperator_f32
    function rm_qinfo_trace_preserving_defect(d, choi, choi_len, result, detail) &
      bind(c, name="rm_qinfo_trace_preserving_defect")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: choi(*)
      integer(c_size_t), value :: choi_len
      real(c_double), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_trace_preserving_defect
    end function rm_qinfo_trace_preserving_defect
    function rm_qinfo_trace_preserving_defect_f32(d, choi, choi_len, result, detail) &
      bind(c, name="rm_qinfo_trace_preserving_defect_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_float), intent(in) :: choi(*)
      integer(c_size_t), value :: choi_len
      real(c_float), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_trace_preserving_defect_f32
    end function rm_qinfo_trace_preserving_defect_f32
    function rm_qinfo_unital_defect(d, choi, choi_len, result, detail) &
      bind(c, name="rm_qinfo_unital_defect")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: choi(*)
      integer(c_size_t), value :: choi_len
      real(c_double), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_unital_defect
    end function rm_qinfo_unital_defect
    function rm_qinfo_unital_defect_f32(d, choi, choi_len, result, detail) &
      bind(c, name="rm_qinfo_unital_defect_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_float), intent(in) :: choi(*)
      integer(c_size_t), value :: choi_len
      real(c_float), intent(out) :: result
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_unital_defect_f32
    end function rm_qinfo_unital_defect_f32
    function rm_qinfo_stinespring_from_kraus(d, kraus, kraus_len, out, out_len, count, detail) &
      bind(c, name="rm_qinfo_stinespring_from_kraus")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: kraus(*)
      integer(c_size_t), value :: kraus_len
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(out) :: count
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_stinespring_from_kraus
    end function rm_qinfo_stinespring_from_kraus
    function rm_qinfo_stinespring_from_kraus_f32(d, kraus, kraus_len, out, out_len, count, detail) &
      bind(c, name="rm_qinfo_stinespring_from_kraus_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_float), intent(in) :: kraus(*)
      integer(c_size_t), value :: kraus_len
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      integer(c_size_t), intent(out) :: count
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_stinespring_from_kraus_f32
    end function rm_qinfo_stinespring_from_kraus_f32
    function rm_qinfo_kraus_from_stinespring(d, n, v, v_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_kraus_from_stinespring")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      integer(c_size_t), value :: n
      complex(c_double), intent(in) :: v(*)
      integer(c_size_t), value :: v_len
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_kraus_from_stinespring
    end function rm_qinfo_kraus_from_stinespring
    function rm_qinfo_kraus_from_stinespring_f32(d, n, v, v_len, out, out_len, detail) &
      bind(c, name="rm_qinfo_kraus_from_stinespring_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      integer(c_size_t), value :: n
      complex(c_float), intent(in) :: v(*)
      integer(c_size_t), value :: v_len
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_kraus_from_stinespring_f32
    end function rm_qinfo_kraus_from_stinespring_f32
    function rm_qinfo_complementary_channel(d, kraus, kraus_len, rho, rho_len, out, out_len, work, work_len, count, detail) &
      bind(c, name="rm_qinfo_complementary_channel")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_double), intent(in) :: kraus(*)
      integer(c_size_t), value :: kraus_len
      complex(c_double), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_double), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_double), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(out) :: count
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_complementary_channel
    end function rm_qinfo_complementary_channel
    function rm_qinfo_complementary_channel_f32(d, kraus, kraus_len, rho, rho_len, out, out_len, work, work_len, count, detail) &
      bind(c, name="rm_qinfo_complementary_channel_f32")
      import :: c_ptr, c_size_t, c_int32_t, c_double, c_float
      integer(c_size_t), value :: d
      complex(c_float), intent(in) :: kraus(*)
      integer(c_size_t), value :: kraus_len
      complex(c_float), intent(in) :: rho(*)
      integer(c_size_t), value :: rho_len
      complex(c_float), intent(inout) :: out(*)
      integer(c_size_t), value :: out_len
      complex(c_float), intent(inout) :: work(*)
      integer(c_size_t), value :: work_len
      integer(c_size_t), intent(out) :: count
      type(c_ptr), value :: detail
      integer(c_int32_t) :: rm_qinfo_complementary_channel_f32
    end function rm_qinfo_complementary_channel_f32
    function c_error_kind(code) bind(c, name="rm_qinfo_error_kind")
      import :: c_int32_t
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: c_error_kind
    end function c_error_kind
    function c_error_kind_name(code) bind(c, name="rm_qinfo_error_kind_name")
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: code
      type(c_ptr) :: c_error_kind_name
    end function c_error_kind_name
    function c_version() bind(c, name="rm_qinfo_version")
      import :: c_ptr
      type(c_ptr) :: c_version
    end function c_version
    function c_strlen(s) bind(c, name="strlen")
      import :: c_ptr, c_size_t
      type(c_ptr), value :: s
      integer(c_size_t) :: c_strlen
    end function c_strlen
  end interface

contains

  ! The kind (1 to 5) of a status code; 0 for success.
  function qinfo_error_kind(code) result(kind)
    integer(c_int32_t), intent(in) :: code
    integer(c_int32_t) :: kind
    kind = c_error_kind(code)
  end function qinfo_error_kind

  function c_to_string(p) result(s)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: chars(:)
    integer :: i, n
    if (.not. c_associated(p)) then
      s = ""
      return
    end if
    n = int(c_strlen(p))
    call c_f_pointer(p, chars, [n])
    allocate (character(len=n) :: s)
    do i = 1, n
      s(i:i) = chars(i)
    end do
  end function c_to_string

  ! The name of the error kind of a status code, for example "invalid_input".
  function qinfo_error_kind_name(code) result(s)
    integer(c_int32_t), intent(in) :: code
    character(len=:), allocatable :: s
    s = c_to_string(c_error_kind_name(code))
  end function qinfo_error_kind_name

  ! The version of the C library.
  function qinfo_version() result(s)
    character(len=:), allocatable :: s
    s = c_to_string(c_version())
  end function qinfo_version
end module ricemath_qinfo
