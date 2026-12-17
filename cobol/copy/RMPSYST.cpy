*> Status codes and constants of the C library of capi/ (ricemath_psychro.h).
*> The header has no struct and no callback, so this copybook has no record layout.
*> A status is 0 for success and 5 for a null output pointer. Any other status is
*> kind + 256 * (input index + 1), or the kind alone when no input is named.
78  RM-OK                    VALUE 0.
78  RM-NULL-OUTPUT           VALUE 5.
78  RM-KIND-OUT-OF-RANGE     VALUE 1.
78  RM-KIND-INCONSISTENT     VALUE 2.
78  RM-KIND-NO-CONVERGENCE   VALUE 3.
78  RM-KIND-NON-FINITE       VALUE 4.
78  RM-INPUT-STEP            VALUE 256.
