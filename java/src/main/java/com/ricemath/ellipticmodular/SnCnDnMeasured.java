package com.ricemath.ellipticmodular;

import java.util.List;

/**
 * The three Jacobi functions sn, cn and dn, each with a standard deviation.
 *
 * @param sn the result for sn
 * @param cn the result for cn
 * @param dn the result for dn
 */
public record SnCnDnMeasured(MeasuredResult sn, MeasuredResult cn, MeasuredResult dn) {
    /**
     * Gives the near_limit warnings of the call.
     *
     * @return the warnings
     */
    public List<String> warnings() {
        return sn.warnings();
    }
}
