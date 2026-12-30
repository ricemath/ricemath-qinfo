      *> Purity of the maximally mixed qubit, and one rejected input.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMQCONST.
       COPY RMQSTRUCT.
       01  RHO                       USAGE COMP-2 OCCURS 8 TIMES.
       01  D                         USAGE BINARY-C-LONG UNSIGNED.
       01  LEN                       USAGE BINARY-C-LONG UNSIGNED.
       01  PURITY                    USAGE COMP-2.
       01  STATUS-CODE               USAGE BINARY-LONG.
       01  SHOWN                     PIC 9.9999.
       PROCEDURE DIVISION.
           MOVE 2 TO D
           MOVE 4 TO LEN
           MOVE 0.5 TO RHO(1)
           MOVE 0 TO RHO(2) RHO(3) RHO(4) RHO(5) RHO(6)
           MOVE 0.5 TO RHO(7)
           MOVE 0 TO RHO(8)
           CALL "rm_qinfo_purity" USING BY VALUE D
               BY REFERENCE RHO(1) BY VALUE LEN
               BY REFERENCE PURITY
               BY REFERENCE RM-QINFO-ERROR-DETAIL
               RETURNING STATUS-CODE
           END-CALL
           MOVE PURITY TO SHOWN
           DISPLAY "status " STATUS-CODE " purity " SHOWN
           MOVE 3 TO LEN
           CALL "rm_qinfo_purity" USING BY VALUE D
               BY REFERENCE RHO(1) BY VALUE LEN
               BY REFERENCE PURITY
               BY REFERENCE RM-QINFO-ERROR-DETAIL
               RETURNING STATUS-CODE
           END-CALL
           INSPECT RM-DETAIL-FIELD REPLACING ALL LOW-VALUE BY SPACE
           DISPLAY "status " STATUS-CODE " field "
               FUNCTION TRIM(RM-DETAIL-FIELD)
           STOP RUN.
