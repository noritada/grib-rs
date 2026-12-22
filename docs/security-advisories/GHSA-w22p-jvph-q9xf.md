# Malformed GRIB2 data packed with complex packing can exhaust memory

## Summary

Applications that decode untrusted GRIB2 data using complex packing, with or without spatial differencing, may consume excessive memory when the group lengths exceed the declared number of encoded points. Small inputs can cause allocations substantially larger than their encoded size.

## Affected usage and impact

The affected paths decode data representation templates 5.2 and 5.3 through `Grib2SubmessageDecoder::dispatch()`. The allocation occurs when the returned iterator first reads a value from the affected group. Reading metadata alone does not trigger these decoding paths.

An attacker who supplies data to an automated decoding service may exhaust its memory or processing resources, causing interruption or process termination. Impact depends on available resources and enforced limits. Catching Rust panics alone does not protect against resource exhaustion or process termination on allocation failure.

No confidentiality or integrity impact has been established. The original report was based on source review.

## Cause

The decoder checks that Section 7 contains enough bits for the packed values but does not check that the sum of the group lengths matches the number of encoded points declared in Section 5. A constant group requires no bits for its individual values. When the iterator reaches the group, the decoder allocates an array for the entire group before returning its first value.

## Mitigation and remediation

Upgrade the `grib` crate to version **0.21.2**, which fixes this issue.

## Version and publication status

The final version of [GHSA-w22p-jvph-q9xf](https://github.com/noritada/grib-rs/security/advisories/GHSA-w22p-jvph-q9xf). The fix is confirmed in `grib` version **0.21.2**. Affected versions of `grib`: `>= 0.2.0, < 0.21.2`.
