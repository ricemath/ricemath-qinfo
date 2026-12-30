      *> rm_qinfo_error_detail (208 bytes). Pass it BY REFERENCE as the
      *> last argument, or pass NULL when you do not want the detail.
       01  RM-QINFO-ERROR-DETAIL.
           05  RM-DETAIL-CODE            USAGE BINARY-LONG.
           05  RM-DETAIL-SET             USAGE BINARY-LONG UNSIGNED.
           05  RM-DETAIL-EXPECTED        USAGE BINARY-C-LONG UNSIGNED.
           05  RM-DETAIL-FOUND           USAGE BINARY-C-LONG UNSIGNED.
           05  RM-DETAIL-INDEX           USAGE BINARY-C-LONG UNSIGNED.
           05  RM-DETAIL-EXPECTED-VALUE  USAGE COMP-2.
           05  RM-DETAIL-FOUND-VALUE     USAGE COMP-2.
           05  RM-DETAIL-FIELD           PIC X(32).
           05  RM-DETAIL-REASON          PIC X(128).
      *> rm_qinfo_complex: two COMP-2 (re, im). rm_qinfo_complex_f32:
      *> two COMP-1. A matrix is a table of these, row-major.
       01  RM-QINFO-COMPLEX.
           05  RM-RE                     USAGE COMP-2.
           05  RM-IM                     USAGE COMP-2.
       01  RM-QINFO-COMPLEX-F32.
           05  RM-RE-F32                 USAGE COMP-1.
           05  RM-IM-F32                 USAGE COMP-1.
