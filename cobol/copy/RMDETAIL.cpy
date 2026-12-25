      *> struct rm_constants_detail. Pass it BY REFERENCE as the last argument.
      *> The C library writes it only when a call fails. The text is padded with 0 bytes.
       01 RM-CONSTANTS-DETAIL.
          05 RM-DETAIL-KIND              USAGE BINARY-LONG.
          05 RM-DETAIL-ARGUMENT          PIC X(32).
          05 RM-DETAIL-REASON            PIC X(96).
