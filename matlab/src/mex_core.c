/* MEX gateway over the ricemath psychro C library (Octave and MATLAB).
 * mex_core.c is the one translation unit; it includes the generated table.
 * Commands: ricemath_psychro_mex('version'), ('functions'), (name, in1, ...). */
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_psychro.h"
#include "ricemath_psychro_comfort.h"
#include "ricemath_psychro_uncertain.h"
#include "ricemath_psychro_mex_table.h"
#include "ricemath_psychro_mex_u_table.h"

/* Buffers fit the plain table and the table of the functions with a standard deviation. */
enum { RM_BUF_IN = RM_MAX_IN + 0 > RM_U_MAX_IN + 0 ? RM_MAX_IN : RM_U_MAX_IN,
       RM_BUF_OUT = RM_MAX_OUT + 0 > RM_U_MAX_OUT + 0 ? RM_MAX_OUT : RM_U_MAX_OUT };

#define RM_ID_USAGE "ricemath:psychro:usage"
#define RM_ID_ARG "ricemath:psychro:argument"

#include "mex_bulk.h"

static const rm_entry *find_entry(const char *name)
{
    const size_t count = sizeof(rm_table) / sizeof(rm_table[0]);
    for (size_t i = 0; i < count; i++) {
        if (strcmp(name, rm_table[i].name) == 0) {
            return &rm_table[i];
        }
    }
    const size_t count_u = sizeof(rm_u_table) / sizeof(rm_u_table[0]);
    for (size_t i = 0; i < count_u; i++) {
        if (strcmp(name, rm_u_table[i].name) == 0) {
            return &rm_u_table[i];
        }
    }
    return NULL;
}

static void fail_status(const rm_entry *entry, int32_t status, size_t element)
{
    const char *kind = rm_psychro_error_kind_name(status);
    char id[96];
    (void)snprintf(id, sizeof id, "ricemath:psychro:%s", kind != NULL ? kind : "unknown");
    mexErrMsgIdAndTxt(id, "%s: %s (status %d, input %d, element %lu)", entry->name,
                      kind != NULL ? kind : "unknown", (int)status, (int)(status / 256),
                      (unsigned long)(element + 1U));
}

/* Check the arguments; return the index (from 1) of the argument that gives the shape. */
static int check_args(const rm_entry *entry, int nrhs, const mxArray *prhs[])
{
    int shape = 1;
    if (nrhs - 1 != entry->nin) {
        mexErrMsgIdAndTxt(RM_ID_ARG, "%s: expected %d inputs, got %d", entry->name, entry->nin,
                          nrhs - 1);
    }
    for (int j = 1; j < nrhs; j++) {
        if (!mxIsDouble(prhs[j]) || mxIsComplex(prhs[j])) {
            mexErrMsgIdAndTxt(RM_ID_ARG, "%s: input %d must be a real double array", entry->name,
                              j);
        }
        if (mxGetNumberOfElements(prhs[j]) == 1U) {
            continue;
        }
        if (mxGetNumberOfElements(prhs[shape]) == 1U) {
            shape = j;
        }
        const mwSize nd = mxGetNumberOfDimensions(prhs[j]);
        if (nd != mxGetNumberOfDimensions(prhs[shape]) ||
            memcmp(mxGetDimensions(prhs[j]), mxGetDimensions(prhs[shape]),
                   (size_t)nd * sizeof(mwSize)) != 0) {
            mexErrMsgIdAndTxt(RM_ID_ARG, "%s: input %d has a different size", entry->name, j);
        }
    }
    return shape;
}

static void run_call(const rm_entry *entry, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    const int shape = check_args(entry, nrhs, prhs);
    const mwSize nd = mxGetNumberOfDimensions(prhs[shape]);
    const mwSize *dims = mxGetDimensions(prhs[shape]);
    const size_t count = mxGetNumberOfElements(prhs[shape]);
    mxArray *outs[RM_BUF_OUT] = {NULL};
    double *dst[RM_BUF_OUT] = {NULL};
    for (int q = 0; q < entry->nout; q++) {
        outs[q] = mxCreateNumericArray(nd, dims, mxDOUBLE_CLASS, mxREAL);
        dst[q] = mxGetPr(outs[q]);
    }
    for (size_t k = 0; k < count; k++) {
        double in[RM_BUF_IN] = {0.0};
        double out[RM_BUF_OUT] = {0.0};
        for (int j = 0; j < entry->nin; j++) {
            const double *src = mxGetPr(prhs[j + 1]);
            in[j] = (mxGetNumberOfElements(prhs[j + 1]) == 1U) ? src[0] : src[k];
        }
        const int32_t status = entry->call(in, out);
        if (status != 0) {
            fail_status(entry, status, k);
        }
        for (int q = 0; q < entry->nout; q++) {
            dst[q][k] = out[q];
        }
    }
    if (entry->nout == 1) {
        plhs[0] = outs[0];
        return;
    }
    const char *names[RM_BUF_OUT] = {NULL};
    for (int q = 0; q < entry->nout; q++) {
        names[q] = entry->outs[q];
    }
    plhs[0] = mxCreateStructMatrix(1, 1, entry->nout, names);
    for (int q = 0; q < entry->nout; q++) {
        mxSetField(plhs[0], 0, names[q], outs[q]);
    }
}

static void list_functions(mxArray *plhs[])
{
    const size_t count = sizeof(rm_table) / sizeof(rm_table[0]);
    const size_t count_u = sizeof(rm_u_table) / sizeof(rm_u_table[0]);
    plhs[0] = mxCreateCellMatrix((mwSize)(count + count_u), 1);
    for (size_t i = 0; i < count; i++) {
        mxSetCell(plhs[0], (mwIndex)i, mxCreateString(rm_table[i].name));
    }
    for (size_t i = 0; i < count_u; i++) {
        mxSetCell(plhs[0], (mwIndex)(count + i), mxCreateString(rm_u_table[i].name));
    }
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char cmd[128];
    if (nrhs < 1 || nlhs > 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], cmd, sizeof cmd) != 0) {
        mexErrMsgIdAndTxt(RM_ID_USAGE, "usage: ricemath_psychro_mex(name, input, ...)");
        return;
    }
    if (strcmp(cmd, "version") == 0) {
        plhs[0] = mxCreateString(rm_psychro_version());
    } else if (strcmp(cmd, "functions") == 0) {
        list_functions(plhs);
    } else if (strcmp(cmd, "bulk") == 0) {
        rm_run_bulk(plhs, nrhs, prhs);
    } else if (strcmp(cmd, "bulk_merge") == 0) {
        rm_run_bulk_merge(plhs, nrhs, prhs);
    } else {
        const rm_entry *entry = find_entry(cmd);
        if (entry == NULL) {
            mexErrMsgIdAndTxt(RM_ID_USAGE, "unknown function %s", cmd);
            return;
        }
        run_call(entry, plhs, nrhs, prhs);
    }
}
