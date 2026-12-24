! Purity of the maximally mixed qubit, and one rejected input.
program example
  use, intrinsic :: iso_c_binding
  use ricemath_qinfo
  implicit none
  complex(c_double) :: rho(4)
  real(c_double) :: purity
  integer(c_int32_t) :: status

  rho = (0.0_c_double, 0.0_c_double)
  rho(1) = (0.5_c_double, 0.0_c_double)
  rho(4) = (0.5_c_double, 0.0_c_double)
  status = rm_qinfo_purity(2_c_size_t, rho, 4_c_size_t, purity, c_null_ptr)
  print "(a,i0,a,f6.4)", "status ", status, " purity ", purity
  status = rm_qinfo_purity(2_c_size_t, rho, 3_c_size_t, purity, c_null_ptr)
  print "(a,i0,a,a)", "status ", status, " kind ", trim(qinfo_error_kind_name(qinfo_error_kind(status)))
end program example
