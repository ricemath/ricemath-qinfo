      * Replays the rows of the fixture file (flattened by flatten.py)
      * through the C library. The file name is the first argument.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT FLAT ASSIGN TO DYNAMIC FNAME
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD  FLAT.
       01  REC                       PIC X(200).
       WORKING-STORAGE SECTION.
       COPY RMQCONST.
       COPY RMQDETAIL.
       01  FNAME                     PIC X(300).
       01  TAG                       PIC X(8).
       01  FN                        PIC X(40).
       01  VAR                       PIC X(40).
       01  ERRN                      PIC X(40).
       01  TXT                       PIC X(64).
       01  TXT2                      PIC X(64).
       01  NINTS                     PIC 9(9).
       01  NARGS                     PIC 9(9).
       01  NOUT                      PIC 9(9).
       01  SCALE                     USAGE COMP-2.
       01  KK                        USAGE COMP-2.
       01  NUMV                      USAGE COMP-2.
       01  NANBITS                   PIC X(8).
       01  NANV REDEFINES NANBITS    USAGE COMP-2.
       01  EPS                       USAGE COMP-2.
       01  TOL                       USAGE COMP-2.
       01  DIFF                      USAGE COMP-2.
       01  I                         PIC 9(9) COMP-5.
       01  J                         PIC 9(9) COMP-5.
       01  T1                        PIC S9(9) COMP-5.
       01  ROWS                      PIC 9(9) VALUE 0.
       01  ERRROWS                   PIC 9(9) VALUE 0.
       01  BAD                       PIC 9(9) VALUE 0.
       01  SKIPPED                   PIC 9(9) VALUE 0.
       01  EOFF                      PIC 9 VALUE 0.
       01  INTS                      USAGE BINARY-C-LONG UNSIGNED
                                     OCCURS 8 TIMES.
       01  ARGS                      USAGE COMP-2 OCCURS 4096 TIMES.
       01  EXPV                      USAGE COMP-2 OCCURS 4096 TIMES.
       01  OUTV                      USAGE COMP-2 OCCURS 70000 TIMES.
       01  OUT2                      USAGE COMP-2 OCCURS 4096 TIMES.
       01  WORKV                     USAGE COMP-2 OCCURS 70000 TIMES.
       01  PAULIS                    USAGE BINARY-LONG OCCURS 16 TIMES.
       01  RES                       USAGE COMP-2.
       01  CNT                       USAGE BINARY-C-LONG UNSIGNED.
       01  STATUS-CODE               USAGE BINARY-LONG.
       01  EXPSTATUS                 PIC S9(9) COMP-5.
       01  D                         USAGE BINARY-C-LONG UNSIGNED.
       01  DA                        USAGE BINARY-C-LONG UNSIGNED.
       01  DB                        USAGE BINARY-C-LONG UNSIGNED.
       01  LA                        USAGE BINARY-C-LONG UNSIGNED.
       01  LB                        USAGE BINARY-C-LONG UNSIGNED.
       01  LC                        USAGE BINARY-C-LONG UNSIGNED.
       01  LW                        USAGE BINARY-C-LONG UNSIGNED.
       01  SEL                       USAGE BINARY-LONG.
       01  PARAM                     USAGE COMP-2.
       01  NULLP                     USAGE POINTER.
       01  HAVE                      PIC 9 VALUE 0.
       PROCEDURE DIVISION.
       MAIN.
           COMPUTE EPS = 2 ** -52
           MOVE X"000000000000F87F" TO NANBITS
           ACCEPT FNAME FROM ARGUMENT-VALUE
           OPEN INPUT FLAT
           PERFORM UNTIL EOFF = 1
               READ FLAT AT END MOVE 1 TO EOFF END-READ
               IF EOFF = 0 PERFORM ONE-ROW END-IF
           END-PERFORM
           CLOSE FLAT
           DISPLAY "rows " ROWS " error rows " ERRROWS
               " not replayed " SKIPPED " failures " BAD
           PERFORM NULL-DETAIL-CHECK
           IF BAD > 0 OR ROWS = 0
               STOP RUN RETURNING 1
           END-IF
           DISPLAY "COBOL REPLAY OK"
           STOP RUN RETURNING 0.

       ONE-ROW.
           PERFORM HEADER-SPLIT
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NINTS
               PERFORM NEXT-NUM
               COMPUTE INTS(I) = NUMV
           END-PERFORM
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NARGS
               PERFORM NEXT-NUM
               MOVE NUMV TO ARGS(I)
           END-PERFORM
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > NOUT
               PERFORM NEXT-NUM
               MOVE NUMV TO EXPV(I)
           END-PERFORM
           ADD 1 TO ROWS
           MOVE 0 TO HAVE
           MOVE -1 TO STATUS-CODE
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 64
               MOVE NANV TO OUTV(I)
           END-PERFORM
           PERFORM DISPATCH
           IF HAVE = 0
               ADD 1 TO SKIPPED
           ELSE
               PERFORM CHECK-ROW
           END-IF.

       HEADER-SPLIT.
           UNSTRING REC DELIMITED BY "|" INTO TAG FN VAR ERRN
               NINTS NARGS NOUT TXT TXT2
           END-UNSTRING
           PERFORM PARSE-NUM
           MOVE NUMV TO SCALE
           MOVE TXT2 TO TXT
           PERFORM PARSE-NUM
           MOVE NUMV TO KK.

       NEXT-NUM.
           READ FLAT AT END MOVE 1 TO EOFF END-READ
           MOVE REC TO TXT
           PERFORM PARSE-NUM.

       PARSE-NUM.
           EVALUATE TRUE
               WHEN TXT(1:3) = "nan"
                   MOVE NANV TO NUMV
               WHEN TXT(1:3) = "inf"
                   MOVE X"000000000000F07F" TO NANBITS
                   MOVE NANV TO NUMV
                   MOVE X"000000000000F87F" TO NANBITS
               WHEN TXT(1:4) = "-inf"
                   MOVE X"000000000000F0FF" TO NANBITS
                   MOVE NANV TO NUMV
                   MOVE X"000000000000F87F" TO NANBITS
               WHEN OTHER
                   COMPUTE NUMV = FUNCTION NUMVAL-F(TXT)
           END-EVALUATE.

       CHECK-ROW.
           IF ERRN(1:1) NOT = "-"
               ADD 1 TO ERRROWS
               IF ERRN(1:12) = "InvalidInput"
                   MOVE 1 TO EXPSTATUS
               ELSE
                   MOVE 2 TO EXPSTATUS
               END-IF
               COMPUTE T1 = FUNCTION MOD(STATUS-CODE, 256)
               IF T1 NOT = EXPSTATUS
                   PERFORM REPORT-BAD
               END-IF
           ELSE
               IF STATUS-CODE NOT = 0
                   PERFORM REPORT-BAD
               ELSE
                   COMPUTE TOL = KK * EPS * SCALE
                   PERFORM VARYING I FROM 1 BY 1 UNTIL I > NOUT
                       COMPUTE DIFF = FUNCTION ABS(OUTV(I) - EXPV(I))
                       IF NOT (DIFF <= TOL)
                           PERFORM REPORT-BAD
                           MOVE NOUT TO I
                       END-IF
                   END-PERFORM
               END-IF
           END-IF.

       REPORT-BAD.
           ADD 1 TO BAD
           DISPLAY "FAIL " FUNCTION TRIM(FN) " " FUNCTION TRIM(VAR)
               " status " STATUS-CODE " row " ROWS.

       NULL-DETAIL-CHECK.
      * An error with no detail record: the caller gets a status.
           SET NULLP TO NULL
           MOVE 1 TO D
           MOVE 99 TO LA
           MOVE 0 TO ARGS(1)
           MOVE 0 TO ARGS(2)
           CALL "rm_qinfo_purity" USING BY VALUE D
               BY REFERENCE ARGS(1) BY VALUE LA
               BY REFERENCE RES BY VALUE NULLP
               RETURNING STATUS-CODE
           END-CALL
           IF STATUS-CODE = 0
               DISPLAY "FAIL expected an error status"
               ADD 1 TO BAD
           END-IF.

       DISPATCH.
           MOVE INTS(1) TO D
           COMPUTE LA = NARGS / 2
           MOVE 1 TO HAVE
           EVALUATE FUNCTION TRIM(FN)
           WHEN "hermitian_eigenvalues"
               COMPUTE LW = D * D
               CALL "rm_qinfo_hermitian_eigenvalues" USING
                   BY VALUE D BY REFERENCE ARGS(1) BY VALUE LA
                   BY REFERENCE OUTV(1) BY VALUE D
                   BY REFERENCE WORKV(1) BY VALUE LW
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "hermitian_eigen"
               COMPUTE LW = D * D
               COMPUTE T1 = D + 1
               CALL "rm_qinfo_hermitian_eigen" USING
                   BY VALUE D BY REFERENCE ARGS(1) BY VALUE LA
                   BY REFERENCE OUTV(1) BY VALUE D
                   BY REFERENCE OUTV(T1) BY VALUE LW
                   BY REFERENCE WORKV(1) BY VALUE LW
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "psd_sqrt"
               COMPUTE LW = D * D
               COMPUTE LB = 2 * D * D
               CALL "rm_qinfo_psd_sqrt" USING
                   BY VALUE D BY REFERENCE ARGS(1) BY VALUE LA
                   BY REFERENCE OUTV(1) BY VALUE LW
                   BY REFERENCE WORKV(1) BY VALUE LB
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "density_from_ket"
               COMPUTE LW = D * D
               CALL "rm_qinfo_density_from_ket" USING
                   BY VALUE D BY REFERENCE ARGS(1) BY VALUE LA
                   BY REFERENCE OUTV(1) BY VALUE LW
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "purity"
               CALL "rm_qinfo_purity" USING
                   BY VALUE D BY REFERENCE ARGS(1) BY VALUE LA
                   BY REFERENCE OUTV(1)
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "kron"
               MOVE INTS(1) TO DA
               MOVE INTS(2) TO DB
               COMPUTE LB = DA * DA
               COMPUTE LC = DB * DB
               COMPUTE T1 = 2 * LB + 1
               COMPUTE LW = DA * DB * DA * DB
               CALL "rm_qinfo_kron" USING
                   BY VALUE DA BY REFERENCE ARGS(1) BY VALUE LB
                   BY VALUE DB BY REFERENCE ARGS(T1) BY VALUE LC
                   BY REFERENCE OUTV(1) BY VALUE LW
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "partial_trace"
               MOVE INTS(1) TO DA
               MOVE INTS(2) TO DB
               PERFORM SUBSYSTEM-SEL
               IF SEL = 0
                   COMPUTE LW = DA * DA
               ELSE
                   COMPUTE LW = DB * DB
               END-IF
               CALL "rm_qinfo_partial_trace" USING
                   BY VALUE DA BY VALUE DB BY VALUE SEL
                   BY REFERENCE ARGS(1) BY VALUE LA
                   BY REFERENCE OUTV(1) BY VALUE LW
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "partial_transpose"
               MOVE INTS(1) TO DA
               MOVE INTS(2) TO DB
               PERFORM SUBSYSTEM-SEL
               COMPUTE LW = DA * DB * DA * DB
               CALL "rm_qinfo_partial_transpose" USING
                   BY VALUE DA BY VALUE DB BY VALUE SEL
                   BY REFERENCE ARGS(1) BY VALUE LA
                   BY REFERENCE OUTV(1) BY VALUE LW
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "negativity"
               MOVE INTS(1) TO DA
               MOVE INTS(2) TO DB
               COMPUTE LW = 2 * DA * DB * DA * DB
               CALL "rm_qinfo_negativity" USING
                   BY VALUE DA BY VALUE DB
                   BY REFERENCE ARGS(1) BY VALUE LA
                   BY REFERENCE WORKV(1) BY VALUE LW
                   BY REFERENCE OUTV(1)
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "log_negativity"
               MOVE INTS(1) TO DA
               MOVE INTS(2) TO DB
               COMPUTE LW = 2 * DA * DB * DA * DB
               CALL "rm_qinfo_log_negativity" USING
                   BY VALUE DA BY VALUE DB
                   BY REFERENCE ARGS(1) BY VALUE LA
                   BY REFERENCE WORKV(1) BY VALUE LW
                   BY REFERENCE OUTV(1)
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "shannon_entropy"
               MOVE NARGS TO LA
               CALL "rm_qinfo_shannon_entropy" USING
                   BY REFERENCE ARGS(1) BY VALUE LA
                   BY REFERENCE OUTV(1)
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "von_neumann_entropy"
               COMPUTE LW = D * D
               CALL "rm_qinfo_von_neumann_entropy" USING
                   BY VALUE D BY REFERENCE ARGS(1) BY VALUE LA
                   BY REFERENCE WORKV(1) BY VALUE LW
                   BY REFERENCE OUTV(1)
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "renyi_entropy"
               COMPUTE LW = D * D
               MOVE ARGS(1) TO PARAM
               COMPUTE LA = (NARGS - 1) / 2
               CALL "rm_qinfo_renyi_entropy" USING
                   BY VALUE D BY VALUE PARAM
                   BY REFERENCE ARGS(2) BY VALUE LA
                   BY REFERENCE WORKV(1) BY VALUE LW
                   BY REFERENCE OUTV(1)
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "relative_entropy"
               PERFORM PAIR-SETUP
               COMPUTE LW = 3 * D * D
               CALL "rm_qinfo_relative_entropy" USING
                   BY VALUE D BY REFERENCE ARGS(1) BY VALUE LB
                   BY REFERENCE ARGS(T1) BY VALUE LB
                   BY REFERENCE WORKV(1) BY VALUE LW
                   BY REFERENCE OUTV(1)
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "fidelity"
               PERFORM PAIR-SETUP
               COMPUTE LW = 4 * D * D
               CALL "rm_qinfo_fidelity" USING
                   BY VALUE D BY REFERENCE ARGS(1) BY VALUE LB
                   BY REFERENCE ARGS(T1) BY VALUE LB
                   BY REFERENCE WORKV(1) BY VALUE LW
                   BY REFERENCE OUTV(1)
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "trace_distance"
               PERFORM PAIR-SETUP
               COMPUTE LW = 2 * D * D
               CALL "rm_qinfo_trace_distance" USING
                   BY VALUE D BY REFERENCE ARGS(1) BY VALUE LB
                   BY REFERENCE ARGS(T1) BY VALUE LB
                   BY REFERENCE WORKV(1) BY VALUE LW
                   BY REFERENCE OUTV(1)
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "bures_distance"
               PERFORM PAIR-SETUP
               COMPUTE LW = 4 * D * D
               CALL "rm_qinfo_bures_distance" USING
                   BY VALUE D BY REFERENCE ARGS(1) BY VALUE LB
                   BY REFERENCE ARGS(T1) BY VALUE LB
                   BY REFERENCE WORKV(1) BY VALUE LW
                   BY REFERENCE OUTV(1)
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "concurrence"
               MOVE 64 TO LW
               CALL "rm_qinfo_concurrence" USING
                   BY REFERENCE ARGS(1) BY VALUE LA
                   BY REFERENCE WORKV(1) BY VALUE LW
                   BY REFERENCE OUTV(1)
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "entanglement_of_formation"
               MOVE 64 TO LW
               CALL "rm_qinfo_entanglement_of_formation" USING
                   BY REFERENCE ARGS(1) BY VALUE LA
                   BY REFERENCE WORKV(1) BY VALUE LW
                   BY REFERENCE OUTV(1)
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "bloch_vector"
               CALL "rm_qinfo_bloch_vector" USING
                   BY REFERENCE ARGS(1) BY VALUE LA
                   BY REFERENCE OUTV(1)
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "density_from_bloch"
               MOVE 4 TO LW
               CALL "rm_qinfo_density_from_bloch" USING
                   BY REFERENCE ARGS(1) BY REFERENCE OUTV(1)
                   BY VALUE LW
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "pauli_expectation"
               PERFORM PAULI-SETUP
               CALL "rm_qinfo_pauli_expectation" USING
                   BY REFERENCE PAULIS(1) BY VALUE LB
                   BY REFERENCE ARGS(1) BY VALUE LA
                   BY REFERENCE OUTV(1)
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "qubit_channel_kraus"
               PERFORM CHANNEL-SEL
               MOVE ARGS(1) TO PARAM
               MOVE 16 TO LW
               CALL "rm_qinfo_qubit_channel_kraus" USING
                   BY VALUE SEL BY VALUE PARAM
                   BY REFERENCE OUTV(1)
                   BY VALUE LW BY REFERENCE CNT
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "apply_kraus"
               COMPUTE T1 = NARGS - 2 * D * D
               IF T1 < 0
                   MOVE 0 TO T1
               END-IF
               COMPUTE LA = T1 / 2
               COMPUTE LB = (NARGS - T1) / 2
               COMPUTE T1 = T1 + 1
               COMPUTE LW = D * D
               CALL "rm_qinfo_apply_kraus" USING
                   BY VALUE D BY REFERENCE ARGS(1) BY VALUE LA
                   BY REFERENCE ARGS(T1) BY VALUE LB
                   BY REFERENCE OUTV(1) BY VALUE LW
                   BY REFERENCE WORKV(1) BY VALUE LW
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "depolarize"
               MOVE ARGS(1) TO PARAM
               COMPUTE LA = (NARGS - 1) / 2
               COMPUTE LW = D * D
               CALL "rm_qinfo_depolarize" USING
                   BY VALUE D BY VALUE PARAM
                   BY REFERENCE ARGS(2) BY VALUE LA
                   BY REFERENCE OUTV(1) BY VALUE LW
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "choi_from_kraus"
               COMPUTE LW = D * D * D * D
               CALL "rm_qinfo_choi_from_kraus" USING
                   BY VALUE D BY REFERENCE ARGS(1) BY VALUE LA
                   BY REFERENCE OUTV(1) BY VALUE LW
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "superoperator_from_kraus"
               COMPUTE LW = D * D * D * D
               CALL "rm_qinfo_superoperator_from_kraus" USING
                   BY VALUE D BY REFERENCE ARGS(1) BY VALUE LA
                   BY REFERENCE OUTV(1) BY VALUE LW
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "ptm_from_kraus"
               IF D < 8
                   COMPUTE LW = 16 ** D
                   COMPUTE LC = 3 * (4 ** D)
               ELSE
                   MOVE 1 TO LW
                   MOVE 3 TO LC
               END-IF
               CALL "rm_qinfo_ptm_from_kraus" USING
                   BY VALUE D BY REFERENCE ARGS(1) BY VALUE LA
                   BY REFERENCE OUTV(1) BY VALUE LW
                   BY REFERENCE WORKV(1) BY VALUE LC
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "kraus_from_choi"
               PERFORM KRAUS-FROM-CHOI
           WHEN "haar_state"
               MOVE NARGS TO LA
               CALL "rm_qinfo_haar_state" USING
                   BY VALUE D BY REFERENCE ARGS(1) BY VALUE LA
                   BY REFERENCE OUTV(1) BY VALUE D
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN "haar_unitary"
               MOVE NARGS TO LA
               COMPUTE LW = D * D
               CALL "rm_qinfo_haar_unitary" USING
                   BY VALUE D BY REFERENCE ARGS(1) BY VALUE LA
                   BY REFERENCE OUTV(1) BY VALUE LW
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
           WHEN OTHER
               MOVE 0 TO HAVE
           END-EVALUATE.

       KRAUS-FROM-CHOI.
      * The fixture holds the operator count, then the Choi matrix the
      * operators rebuild. Rebuild it with choi_from_kraus.
           COMPUTE LW = D * D * D * D
           COMPUTE LC = 2 * D * D * D * D
           CALL "rm_qinfo_kraus_from_choi" USING
               BY VALUE D BY REFERENCE ARGS(1) BY VALUE LA
               BY REFERENCE WORKV(1) BY VALUE LW
               BY REFERENCE OUTV(1) BY VALUE LC
               BY REFERENCE CNT
               BY REFERENCE RM-QINFO-ERROR-DETAIL
               RETURNING STATUS-CODE
           END-CALL
           IF STATUS-CODE = 0
               COMPUTE LB = CNT * D * D
               CALL "rm_qinfo_choi_from_kraus" USING
                   BY VALUE D BY REFERENCE OUTV(1) BY VALUE LB
                   BY REFERENCE OUT2(1) BY VALUE LW
                   BY REFERENCE RM-QINFO-ERROR-DETAIL
                   RETURNING STATUS-CODE
               END-CALL
               MOVE CNT TO T1
               MOVE EXPV(1) TO PARAM
               IF PARAM NOT = T1
                   PERFORM REPORT-BAD
               END-IF
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > NOUT - 1
                   COMPUTE J = I + 1
                   MOVE EXPV(J) TO EXPV(I)
                   MOVE OUT2(I) TO WORKV(I)
               END-PERFORM
               SUBTRACT 1 FROM NOUT
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > NOUT
                   MOVE WORKV(I) TO OUTV(I)
               END-PERFORM
           END-IF.

       PAIR-SETUP.
           COMPUTE LB = D * D
           COMPUTE T1 = 2 * LB + 1.

       SUBSYSTEM-SEL.
           IF VAR(1:1) = "B"
               MOVE RM-QINFO-SUBSYSTEM-B TO SEL
           ELSE
               MOVE RM-QINFO-SUBSYSTEM-A TO SEL
           END-IF.

       PAULI-SETUP.
           MOVE 0 TO LB
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 16
               OR VAR(I:1) = SPACE OR VAR(I:1) = "-"
               EVALUATE VAR(I:1)
                   WHEN "I"
                       MOVE RM-QINFO-PAULI-I TO PAULIS(I)
                   WHEN "X"
                       MOVE RM-QINFO-PAULI-X TO PAULIS(I)
                   WHEN "Y"
                       MOVE RM-QINFO-PAULI-Y TO PAULIS(I)
                   WHEN "Z"
                       MOVE RM-QINFO-PAULI-Z TO PAULIS(I)
               END-EVALUATE
               ADD 1 TO LB
           END-PERFORM.

       CHANNEL-SEL.
           EVALUATE FUNCTION TRIM(VAR)
               WHEN "BitFlip"
                   MOVE RM-QINFO-CHANNEL-BIT-FLIP TO SEL
               WHEN "PhaseFlip"
                   MOVE RM-QINFO-CHANNEL-PHASE-FLIP TO SEL
               WHEN "BitPhaseFlip"
                   MOVE RM-QINFO-CHANNEL-BIT-PHASE-FLIP TO SEL
               WHEN "Depolarizing"
                   MOVE RM-QINFO-CHANNEL-DEPOLARIZING TO SEL
               WHEN "AmplitudeDamping"
                   MOVE RM-QINFO-CHANNEL-AMPLITUDE-DAMPING TO SEL
               WHEN "PhaseDamping"
                   MOVE RM-QINFO-CHANNEL-PHASE-DAMPING TO SEL
           END-EVALUATE.
