use std::iter::{self, Take};

use num::ToPrimitive;

pub(crate) use self::diff::SpatialDifferencingDecodeIterator;
use self::{
    diff::{
        FirstOrderSpatialDifferencingDecodeIterator, SecondOrderSpatialDifferencingDecodeIterator,
    },
    missing::DecodedValue::{self, Missing1, Missing2, Normal},
};
use crate::{
    Grib2GpvUnpack,
    decoder::{
        DecodeError, Grib2SubmessageDecoder,
        simple::*,
        stream::{BitStream, NBitwiseIterator},
    },
    def::grib2::{table::SpatialDifferencingOrder, template::param_set},
};

pub(crate) struct Complex<'d>(
    pub(crate) &'d Grib2SubmessageDecoder,
    pub(crate) &'d crate::def::grib2::template::Template5_2,
);

impl<'d> Grib2GpvUnpack for Complex<'d> {
    type Iter<'a>
        = SimplePackingDecoder<ComplexPackingDecoded<'d>>
    where
        Self: 'a;

    fn iter<'a>(&'a self) -> Result<Self::Iter<'d>, DecodeError> {
        let Self(target, template) = self;
        super::orig_field_type_is_supported(template.orig_field_type.0)?;

        if template.complex.group_splitting_method.0 != 1 {
            return Err(DecodeError::NotSupported(
                "GRIB2 code table 5.4 (group splitting method)",
                template.complex.group_splitting_method.0.into(),
            ));
        }

        if template.complex.missing_value_management.0 > 2 {
            return Err(DecodeError::NotSupported(
                "GRIB2 code table 5.5 (missing value management for complex packing)",
                template.complex.missing_value_management.0.into(),
            ));
        }

        let sect7_data = target.sect7_payload();

        let unpacked_data = decode_complex_packing(
            &template.complex,
            target.num_encoded_points(),
            sect7_data,
            0,
            template.simple.num_bits,
            0,
        )?;
        let decoder = NonZeroSimplePackingDecoder::new(unpacked_data, &template.simple);
        let decoder = SimplePackingDecoder::NonZeroLength(decoder);
        Ok(decoder)
    }
}

pub(crate) struct ComplexSpatial<'d>(
    pub(crate) &'d Grib2SubmessageDecoder,
    pub(crate) &'d crate::def::grib2::template::Template5_3,
);

impl<'d> Grib2GpvUnpack for ComplexSpatial<'d> {
    type Iter<'a>
        = SimplePackingDecoder<
        SpatialDifferencingDecodeIterator<ComplexPackingDecoded<'d>, std::vec::IntoIter<i64>>,
    >
    where
        Self: 'a;

    fn iter<'a>(&'a self) -> Result<Self::Iter<'d>, DecodeError> {
        let Self(target, template) = self;
        super::orig_field_type_is_supported(template.orig_field_type.0)?;

        if template.spatial_diff_order != SpatialDifferencingOrder::FirstOrder
            && template.spatial_diff_order != SpatialDifferencingOrder::SecondOrder
        {
            return Err(DecodeError::NotSupported(
                "GRIB2 code table 5.6 (order of spatial differencing)",
                template.spatial_diff_order.0.into(),
            ));
        }

        if template.complex.group_splitting_method.0 != 1 {
            return Err(DecodeError::NotSupported(
                "GRIB2 code table 5.4 (group splitting method)",
                template.complex.group_splitting_method.0.into(),
            ));
        }

        if template.complex.missing_value_management.0 > 2 {
            return Err(DecodeError::NotSupported(
                "GRIB2 code table 5.5 (missing value management for complex packing)",
                template.complex.missing_value_management.0.into(),
            ));
        }

        let sect7_data = target.sect7_payload();
        let sect7_params = diff::SpatialDifferencingExtraDescriptors::new(
            template.spatial_diff_order.0,
            template.num_extra_desc_octets,
            sect7_data,
        )?;

        let unpacked_data = decode_complex_packing(
            &template.complex,
            target.num_encoded_points(),
            sect7_data,
            sect7_params.len(),
            template.simple.num_bits,
            sect7_params.minimum(),
        )?;
        let first_values = sect7_params.first_values();
        let first_values = first_values.collect::<Vec<_>>().into_iter();
        let spdiff_unpacked = match template.spatial_diff_order {
            SpatialDifferencingOrder::FirstOrder => SpatialDifferencingDecodeIterator::FirstOrder(
                FirstOrderSpatialDifferencingDecodeIterator::new(unpacked_data, first_values),
            ),
            SpatialDifferencingOrder::SecondOrder => {
                SpatialDifferencingDecodeIterator::SecondOrder(
                    SecondOrderSpatialDifferencingDecodeIterator::new(unpacked_data, first_values),
                )
            }
            _ => unreachable!(),
        };
        let decoder = NonZeroSimplePackingDecoder::new(spdiff_unpacked, &template.simple);
        let decoder = SimplePackingDecoder::NonZeroLength(decoder);
        Ok(decoder)
    }
}

pub(crate) type ComplexPackingDecoded<'d> = iter::Flatten<
    ComplexPackingValueDecodeIterator<
        'd,
        Take<BitStream<&'d [u8]>>,
        Take<WithOffset<&'d [u8]>>,
        iter::Chain<Take<WithOffset<&'d [u8]>>, iter::Once<u32>>,
    >,
>;

fn decode_complex_packing<'a>(
    complex_param: &'a param_set::ComplexPacking,
    num_encoded_points: usize,
    sect7_data: &'a [u8],
    sect7_offset: usize,
    num_bits: u8,
    z_min: i32,
) -> Result<ComplexPackingDecoded<'a>, DecodeError> {
    fn get_octet_length(num_bits: u8, num_groups: usize) -> Result<usize, DecodeError> {
        // The helper function `num_octets` uses `usize::div_ceil(8)` to perform
        // addition with boundary checks.
        num_groups
            .checked_mul(usize::from(num_bits))
            .map(super::helpers::num_octets)
            .ok_or(DecodeError::LengthMismatch)
    }

    let num_groups = complex_param.num_groups as usize;
    if num_groups == 0
        || num_bits > 31
        || complex_param.num_group_width_bits > 32
        || complex_param.num_group_len_bits > 32
    {
        return Err(DecodeError::LengthMismatch);
    }
    let num_nonlast_groups = num_groups - 1;
    let params_end_octet = sect7_offset;
    let group_refs_end_octet = params_end_octet
        .checked_add(get_octet_length(num_bits, num_groups)?)
        .ok_or(DecodeError::LengthMismatch)?;
    let group_widths_end_octet = group_refs_end_octet
        .checked_add(get_octet_length(
            complex_param.num_group_width_bits,
            num_groups,
        )?)
        .ok_or(DecodeError::LengthMismatch)?;
    let group_lens_end_octet = group_widths_end_octet
        .checked_add(get_octet_length(
            complex_param.num_group_len_bits,
            num_groups,
        )?)
        .ok_or(DecodeError::LengthMismatch)?;
    if group_lens_end_octet > sect7_data.len() {
        return Err(DecodeError::LengthMismatch);
    }

    // The decoder below is lazy and reads each group's values only when the
    // iterator is consumed. Calculate the required data size eagerly so that
    // truncated Section 7 data is rejected here instead of causing an
    // out-of-bounds access during decoding.
    let (required_data_bits, remaining_points) = BitStream::new(
        &sect7_data[group_refs_end_octet..group_widths_end_octet],
        usize::from(complex_param.num_group_width_bits),
        num_groups,
    )
    .map(|width| {
        width
            .checked_add(u32::from(complex_param.group_width_ref))
            .ok_or(DecodeError::LengthMismatch)
    })
    .take(num_groups)
    .zip(
        BitStream::new(
            &sect7_data[group_widths_end_octet..group_lens_end_octet],
            usize::from(complex_param.num_group_len_bits),
            num_nonlast_groups,
        )
        .map(|length| {
            length
                .checked_mul(u32::from(complex_param.group_len_inc))
                .and_then(|length| length.checked_add(complex_param.group_len_ref))
                .ok_or(DecodeError::LengthMismatch)
        })
        .take(num_nonlast_groups)
        .chain(iter::once(Ok(complex_param.group_len_last))),
    )
    .try_fold(
        (0_usize, num_encoded_points),
        |(bits, remaining), (width, length)| {
            let width = width?;
            let length = length?;
            if width >= 32 {
                return Err(DecodeError::LengthMismatch);
            }
            let group_bits = (width as usize)
                .checked_mul(length as usize)
                .ok_or(DecodeError::LengthMismatch)?;
            Ok::<_, DecodeError>((
                bits.checked_add(group_bits)
                    .ok_or(DecodeError::LengthMismatch)?,
                remaining
                    .checked_sub(length as usize)
                    .ok_or(DecodeError::LengthMismatch)?,
            ))
        },
    )?;
    if remaining_points != 0
        || get_octet_length(1, required_data_bits)? > sect7_data[group_lens_end_octet..].len()
    {
        return Err(DecodeError::LengthMismatch);
    }

    let group_refs_iter = BitStream::new(
        &sect7_data[params_end_octet..group_refs_end_octet],
        usize::from(num_bits),
        num_groups,
    );
    let group_refs_iter = group_refs_iter.take(num_groups);

    let group_widths_iter = WithOffset::new(
        BitStream::new(
            &sect7_data[group_refs_end_octet..group_widths_end_octet],
            usize::from(complex_param.num_group_width_bits),
            num_groups,
        ),
        u32::from(complex_param.group_width_ref),
        1,
    )
    .take(num_groups);

    let group_lens_iter = WithOffset::new(
        BitStream::new(
            &sect7_data[group_widths_end_octet..group_lens_end_octet],
            usize::from(complex_param.num_group_len_bits),
            num_nonlast_groups,
        ),
        complex_param.group_len_ref,
        u32::from(complex_param.group_len_inc),
    )
    .take(num_nonlast_groups)
    .chain(iter::once(complex_param.group_len_last));

    Ok(ComplexPackingValueDecodeIterator::new(
        group_refs_iter,
        group_widths_iter,
        group_lens_iter,
        complex_param.missing_value_management.0,
        num_bits,
        z_min,
        &sect7_data[group_lens_end_octet..],
    )
    .flatten())
}

// Types of closures with captures cannot be denoted.
// Waiting for `type_alias_impl_trait` (TAIT) getting into stable.
pub(crate) struct WithOffset<T> {
    stream: BitStream<T>,
    offset: u32,
    inc: u32,
}

impl<T> WithOffset<T> {
    fn new(stream: BitStream<T>, offset: u32, inc: u32) -> Self {
        Self {
            stream,
            offset,
            inc,
        }
    }
}

impl<T> Iterator for WithOffset<T>
where
    T: AsRef<[u8]>,
{
    type Item = u32;

    fn next(&mut self) -> Option<Self::Item> {
        self.stream.next().map(|v| v * self.inc + self.offset)
    }
}

#[derive(Clone)]
pub(crate) struct ComplexPackingValueDecodeIterator<'d, I, J, K> {
    ref_iter: I,
    width_iter: J,
    length_iter: K,
    missing_value_management: u8,
    num_bits: u8,
    z_min: i32,
    data: &'d [u8],
    pos: usize,
    start_offset_bits: usize,
}

impl<'d, I, J, K> ComplexPackingValueDecodeIterator<'d, I, J, K> {
    pub(crate) fn new(
        ref_iter: I,
        width_iter: J,
        length_iter: K,
        missing_value_management: u8,
        num_bits: u8,
        z_min: i32,
        data: &'d [u8],
    ) -> Self {
        Self {
            ref_iter,
            width_iter,
            length_iter,
            missing_value_management,
            num_bits,
            z_min,
            data,
            pos: 0,
            start_offset_bits: 0,
        }
    }
}

pub(crate) enum GroupValues<'d> {
    Constant(iter::RepeatN<DecodedValue<i32>>),
    Packed {
        values: Take<NBitwiseIterator<&'d [u8]>>,
        reference: u32,
        missing1: u32,
        missing2: u32,
        missing_value_management: u8,
        z_min: i32,
    },
}

impl Iterator for GroupValues<'_> {
    type Item = DecodedValue<i32>;

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::Constant(values) => values.next(),
            Self::Packed {
                values,
                reference,
                missing1,
                missing2,
                missing_value_management,
                z_min,
            } => values.next().map(|value| {
                if *missing_value_management > 0 && value == *missing1 {
                    Missing1
                } else if *missing_value_management == 2 && value == *missing2 {
                    Missing2
                } else {
                    Normal((value + *reference) as i32 + *z_min)
                }
            }),
        }
    }
}

impl<'d, I, J, K, N, O, P> Iterator for ComplexPackingValueDecodeIterator<'d, I, J, K>
where
    I: Iterator<Item = N>,
    J: Iterator<Item = O>,
    K: Iterator<Item = P>,
    N: ToPrimitive,
    O: ToPrimitive,
    P: ToPrimitive,
{
    type Item = GroupValues<'d>;

    fn next(&mut self) -> Option<Self::Item> {
        match (
            self.ref_iter.next(),
            self.width_iter.next(),
            self.length_iter.next(),
        ) {
            (Some(_ref), Some(width), Some(length)) if width.to_usize().unwrap() == 0 => {
                // The specification states as follows: "For groups with a
                // constant value, associated field width is 0,
                // and no incremental data are physically present."
                let _ref = _ref.to_u32().unwrap();
                let length = length.to_usize().unwrap();
                let missing1: u32 = (1 << self.num_bits) - 1;
                // if missing1 == 0 (i.e. width == 0), missing2 should not be
                // used, so it can be set to any value.
                let missing2 = if missing1 == 0 { 0 } else { missing1 - 1 };

                let value = if self.missing_value_management > 0 && _ref == missing1 {
                    Missing1
                } else if self.missing_value_management == 2 && _ref == missing2 {
                    Missing2
                } else {
                    Normal(_ref as i32 + self.z_min)
                };
                Some(GroupValues::Constant(iter::repeat_n(value, length)))
            }
            (Some(_ref), Some(width), Some(length)) => {
                let (_ref, width, length) = (
                    _ref.to_u32().unwrap(),
                    width.to_usize().unwrap(),
                    length.to_usize().unwrap(),
                );
                let bits = self.start_offset_bits + width * length;
                let (pos_end, offset_bits) = (self.pos + bits / 8, bits % 8);
                let offset_byte = usize::from(offset_bits > 0);
                let missing1: u32 = (1 << width) - 1;
                let missing2 = missing1 - 1;
                let values =
                    NBitwiseIterator::new(&self.data[self.pos..pos_end + offset_byte], width)
                        .with_offset(self.start_offset_bits)
                        .take(length);
                self.pos = pos_end;
                self.start_offset_bits = offset_bits;
                Some(GroupValues::Packed {
                    values,
                    reference: _ref,
                    missing1,
                    missing2,
                    missing_value_management: self.missing_value_management,
                    z_min: self.z_min,
                })
            }
            _ => None,
        }
    }
}

mod diff;
mod missing;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::def::grib2::table::{ComplexPackingMissingValueManagement, GroupSplittingMethod};

    #[test]
    fn large_constant_group_is_streamed() {
        let mut values = ComplexPackingValueDecodeIterator::new(
            [3_u32].into_iter(),
            [0_u32].into_iter(),
            [u32::MAX].into_iter(),
            0,
            2,
            0,
            &[],
        )
        .flatten();
        assert_eq!(values.next(), Some(Normal(3)));
        assert_eq!(values.next(), Some(Normal(3)));
    }
    fn params() -> param_set::ComplexPacking {
        param_set::ComplexPacking {
            group_splitting_method: GroupSplittingMethod(1),
            missing_value_management: ComplexPackingMissingValueManagement(0),
            primary_missing_value: 0,
            secondary_missing_value: 0,
            num_groups: 1,
            group_width_ref: 0,
            num_group_width_bits: 1,
            group_len_ref: 0,
            group_len_inc: 1,
            group_len_last: 1,
            num_group_len_bits: 1,
        }
    }

    macro_rules! metadata_range_tests {
        (
            $(
                ($name:ident, $data:expr, $offset:expr, $bits:expr, $params:expr, $expected:expr $(,)?)
            ),*
            $(,)?
        ) => ($(
            #[test]
            fn $name() {
                let params = $params;
                let actual = decode_complex_packing(&params, 1, &$data, $offset, $bits, 0);
                assert_eq!(actual.map(|_| ()), $expected);
            }
        )*);
    }

    metadata_range_tests! {
        (
            complex_packing_rejects_truncated_group_metadata,
            [0, 0],
            0,
            1,
            params(),
            Err(DecodeError::LengthMismatch),
        ),
        (metadata_exact_fit, [0; 3], 0, 1, params(), Ok(())),
        (metadata_offset_exact_fit, [0; 5], 2, 1, params(), Ok(())),
        (metadata_offset_truncated, [0; 4], 2, 1, params(), Err(DecodeError::LengthMismatch)),
        // Each of the three descriptor arrays occupies ceil(3 * 3 / 8) = 2 bytes.
        (metadata_rounds_each_array_to_octets, [0; 6], 0, 3,
            param_set::ComplexPacking {
                num_groups: 3,
                num_group_width_bits: 3,
                num_group_len_bits: 3,
                ..params()
            }, Ok(())),
        (metadata_rounded_arrays_truncated, [0; 5], 0, 3,
            param_set::ComplexPacking {
                num_groups: 3,
                num_group_width_bits: 3,
                num_group_len_bits: 3,
                ..params()
            }, Err(DecodeError::LengthMismatch)),
        (
            metadata_accepts_32_bit_width_and_length_descriptors,
            [0; 16],
            0,
            0,
            param_set::ComplexPacking {
                num_groups: 2,
                num_group_width_bits: 32,
                group_len_ref: 1,
                num_group_len_bits: 32,
                ..params()
            }, Ok(()),
        ),
        (
            metadata_rejects_33_bit_length_descriptors,
            [0; 5],
            0,
            0,
            param_set::ComplexPacking {
                num_group_width_bits: 0,
                num_group_len_bits: 33,
                ..params()
            }, Err(DecodeError::LengthMismatch),
        ),
        // This product exceeds u32::MAX and used to wrap to zero without overflow checks.
        // On 32-bit targets the checked multiplication must instead return an error.
        (metadata_reference_bit_count_exceeds_u32, [0; 0], 0, 2,
            param_set::ComplexPacking {
                num_groups: 1 << 31,
                num_group_width_bits: 0,
                num_group_len_bits: 0,
                ..params()
            }, Err(DecodeError::LengthMismatch)),
        (metadata_width_bit_count_exceeds_u32, [0; 0], 0, 0,
            param_set::ComplexPacking {
                num_groups: 1 << 31,
                num_group_width_bits: 2,
                num_group_len_bits: 0,
                ..params()
            }, Err(DecodeError::LengthMismatch)),
        (metadata_length_bit_count_exceeds_u32, [0; 0], 0, 0,
            param_set::ComplexPacking {
                num_groups: 1 << 31,
                num_group_width_bits: 0,
                num_group_len_bits: 2,
                ..params()
            }, Err(DecodeError::LengthMismatch)),
        (metadata_reference_end_overflows, [0; 0], usize::MAX, 1,
            params(), Err(DecodeError::LengthMismatch)),
        (metadata_width_end_overflows, [0; 0], usize::MAX - 1, 1,
            params(), Err(DecodeError::LengthMismatch)),
        (metadata_length_end_overflows, [0; 0], usize::MAX - 2, 1,
            params(), Err(DecodeError::LengthMismatch)),
    }

    #[cfg(target_pointer_width = "32")]
    #[test]
    fn complex_packing_rejects_overflowing_group_size_at_maximum_group_count() {
        let params = param_set::ComplexPacking {
            num_groups: u32::MAX,
            group_width_ref: 2,
            num_group_width_bits: 0,
            group_len_ref: u32::MAX,
            num_group_len_bits: 0,
            ..params()
        };

        // The group count equals usize::MAX, and the first group's size
        // overflows.
        let actual = decode_complex_packing(&params, &[], 0, 0, 0);

        assert!(matches!(actual, Err(DecodeError::LengthMismatch)));
    }

    #[test]
    fn complex_packing_group_iterator_yields_and_stops() {
        let mut groups = ComplexPackingValueDecodeIterator::new(
            [1u32].into_iter(),
            [0u32].into_iter(),
            [1u32].into_iter(),
            0,
            1,
            0,
            Vec::new(),
        );

        assert_eq!(groups.next(), Some(vec![Normal(1)]));
        assert_eq!(groups.next(), None);
    }

    macro_rules! reference_width_tests {
        (
            $(
                ($name:ident, $data:expr, $bits:expr, $groups:expr, $last_length:expr, $expected:expr $(,)?)
            ),*
            $(,)?
        ) => ($(
            #[test]
            fn $name() {
                // Constant groups need no packed values. Descriptor widths of
                // zero isolate reference-width and group-count validation.
                let params = param_set::ComplexPacking {
                    num_groups: $groups,
                    num_group_width_bits: 0,
                    group_len_ref: 1,
                    group_len_last: $last_length,
                    num_group_len_bits: 0,
                    ..params()
                };
                let actual = decode_complex_packing(&params, $groups - 1 + $last_length, &$data, 0, $bits, 0)
                    .map(|values| values.collect::<Vec<_>>());
                assert_eq!(actual, $expected);
            }
        )*);
    }

    reference_width_tests! {
        (
            complex_packing_accepts_zero_reference_width,
            [],
            0,
            1,
            1,
            Ok(vec![Normal(0)]),
        ),
        (
            complex_packing_accepts_31_bit_reference_width,
            // The 31-bit reference is i32::MAX, followed by one padding bit.
            // With missing-value management disabled it is a normal value.
            [0xff, 0xff, 0xff, 0xfe],
            31,
            1,
            1,
            Ok(vec![Normal(i32::MAX)]),
        ),
        (
            complex_packing_reads_multiple_group_references,
            // One-bit references 0 and 1, followed by six padding bits.
            // The first group has length 1; the last uses its explicit length 2.
            [0x40],
            1,
            2,
            2,
            Ok(vec![Normal(0), Normal(1), Normal(1)]),
        ),
        (
            complex_packing_rejects_maximum_reference_width,
            // Enough bytes for the declared reference: rejection must not
            // depend on truncated metadata.
            [0; 32],
            u8::MAX,
            1,
            1,
            Err(DecodeError::LengthMismatch),
        ),
    }

    // This normal-path test covers multiple groups, different widths per
    // group, reference/increment-based lengths, an explicit final-group
    // length, and packed values spanning the group boundary.
    #[test]
    fn complex_packing_decodes_nonzero_group_widths_and_lengths() {
        let params = param_set::ComplexPacking {
            num_groups: 2,
            group_width_ref: 0,
            num_group_width_bits: 2,
            group_len_ref: 1,
            group_len_inc: 1,
            group_len_last: 3,
            num_group_len_bits: 2,
            ..params()
        };

        // References: [1, 2], widths: [1, 2], first length descriptor: 1
        // (giving a length of 2), and packed values: [0, 1] and [2, 0, 3].
        let actual = decode_complex_packing(&params, 5, &[0x60, 0x60, 0x40, 0x63], 0, 2, 0)
            .map(|values| values.collect::<Vec<_>>());

        assert_eq!(
            actual,
            Ok(vec![Normal(1), Normal(2), Normal(4), Normal(2), Normal(5)])
        );
    }

    #[test]
    fn complex_packing_decodes_secondary_missing_value_in_constant_groups() {
        let params = param_set::ComplexPacking {
            missing_value_management: ComplexPackingMissingValueManagement(2),
            num_groups: 3,
            num_group_width_bits: 0,
            group_len_ref: 1,
            num_group_len_bits: 0,
            ..params()
        };

        // Two-bit references 11, 10, and 01, followed by two padding bits.
        let actual = decode_complex_packing(&params, &[0b11_10_01_00], 0, 2, 0)
            .map(|values| values.collect::<Vec<_>>());

        assert_eq!(actual, Ok(vec![Missing1, Missing2, Normal(1)]));
    }

    #[test]
    fn complex_packing_decodes_secondary_missing_value_in_nonconstant_group() {
        let params = param_set::ComplexPacking {
            missing_value_management: ComplexPackingMissingValueManagement(2),
            group_width_ref: 2,
            num_group_width_bits: 0,
            group_len_last: 4,
            num_group_len_bits: 0,
            ..params()
        };

        // Reference 01, then packed two-bit values 00, 11, 10, and 01.
        let data = [0b01_00_00_00, 0b00_11_10_01];
        let actual = decode_complex_packing(&params, &data, 0, 2, 0)
            .map(|values| values.collect::<Vec<_>>());

        assert_eq!(actual, Ok(vec![Normal(1), Missing1, Missing2, Normal(2)]));
    }

    macro_rules! complex_packing_rejection_tests {
        (
            $(
                ($name:ident, $params:expr, $points:expr, $data:expr, $bits:expr $(,)?)
            ),*
            $(,)?
        ) => ($(
            #[test]
            fn $name() {
                let params = $params;
                let data = $data;
                let actual = decode_complex_packing(&params, $points, &data, 0, $bits, 0);
                assert!(matches!(
                    actual,
                    Err(DecodeError::LengthMismatch)
                ));
            }
        )*);
    }

    complex_packing_rejection_tests! {
        (complex_packing_rejects_excess_points, params(), 0, [0, 0], 0),
        (complex_packing_rejects_missing_points, params(), 2, [0, 0], 0),
        (complex_packing_rejects_zero_groups,
            param_set::ComplexPacking {
                num_groups: 0,
                ..params()
            }, 0, [], 1),
        (complex_packing_rejects_truncated_group_values,
            param_set::ComplexPacking {
                num_groups: 2,
                group_width_ref: 1,
                num_group_width_bits: 0,
                group_len_ref: 4,
                group_len_last: 4,
                num_group_len_bits: 0,
                ..params()
            }, 8, [0], 1),
        (complex_packing_rejects_group_widths_that_overflow_value_markers,
            param_set::ComplexPacking {
                num_group_width_bits: 8,
                num_group_len_bits: 0,
                ..params()
            }, 1, [32, 0, 0, 0, 0], 0),
        (complex_packing_rejects_reference_widths_that_overflow_value_markers,
            param_set::ComplexPacking {
                num_group_width_bits: 0,
                ..params()
            }, 1, [0, 0, 0, 0, 0], 32),
        (complex_packing_rejects_overflowing_group_length,
            param_set::ComplexPacking {
                num_groups: 2,
                num_group_width_bits: 0,
                group_len_ref: u32::MAX,
                ..params()
            }, 1, [0x80], 0),
        (complex_packing_rejects_overflowing_group_width,
            param_set::ComplexPacking {
                num_group_width_bits: 32,
                group_width_ref: 1,
                num_group_len_bits: 0,
                ..params()
            }, 1, [0xff, 0xff, 0xff, 0xff], 0),
    }

    #[test]
    fn dispatch_accepts_primary_and_secondary_missing_values()
    -> Result<(), Box<dyn std::error::Error>> {
        for (template, extra_descriptors, expected) in
            [(2_u16, &[][..], [0.0, 1.0]), (3, &[4, 0][..], [4.0, 5.0])]
        {
            let mut sect5 = vec![0; 47];
            if template == 3 {
                sect5.extend_from_slice(&[1, 1]); // First order, one octet per descriptor.
            }
            let len = sect5.len() as u32;
            sect5[..4].copy_from_slice(&len.to_be_bytes());
            sect5[4] = 5;
            sect5[5..9].copy_from_slice(&4u32.to_be_bytes());
            sect5[9..11].copy_from_slice(&template.to_be_bytes());
            sect5[21] = 1; // General group splitting.
            sect5[22] = 2; // Primary and secondary missing values.
            sect5[31..35].copy_from_slice(&1u32.to_be_bytes());
            sect5[35] = 2; // Two bits per packed value in the group.
            sect5[42..46].copy_from_slice(&4u32.to_be_bytes());
            let sect6 = vec![0, 0, 0, 6, 6, 255]; // No bitmap.
            let mut sect7 = vec![0, 0, 0, 6 + extra_descriptors.len() as u8, 7];
            sect7.extend_from_slice(extra_descriptors);
            sect7.push(0b00_11_10_01);
            let decoder = Grib2SubmessageDecoder::new(4, sect5, sect6, sect7)?;

            let values = decoder.dispatch()?.collect::<Vec<_>>();

            assert_eq!(values.len(), 4);
            assert_eq!([values[0], values[3]], expected);
            assert!(values[1..3].iter().all(|value| value.is_nan()));
        }
        Ok(())
    }

    #[test]
    fn dispatch_rejects_truncated_complex_metadata() -> Result<(), Box<dyn std::error::Error>> {
        // Section 5: template 5.2, one point and one group. Each descriptor
        // array needs one byte (one entry encoded with one bit).
        let mut sect5 = vec![0; 47];
        sect5[..4].copy_from_slice(&47u32.to_be_bytes());
        sect5[4] = 5;
        sect5[5..9].copy_from_slice(&1u32.to_be_bytes());
        sect5[9..11].copy_from_slice(&2u16.to_be_bytes());
        sect5[19] = 1; // Bits per group reference.
        sect5[21] = 1; // General group splitting.
        sect5[31..35].copy_from_slice(&1u32.to_be_bytes());
        sect5[36] = 1; // Bits per group width.
        sect5[41] = 1; // Group length increment.
        sect5[42..46].copy_from_slice(&1u32.to_be_bytes());
        sect5[46] = 1; // Bits per scaled group length.
        let sect6 = vec![0, 0, 0, 6, 6, 255]; // No bitmap.
        let sect7 = vec![0, 0, 0, 7, 7, 0, 0]; // Only two descriptor bytes.
        let decoder = Grib2SubmessageDecoder::new(1, sect5, sect6, sect7)?;

        assert!(matches!(
            decoder.dispatch(),
            Err(crate::GribError::DecodeError(DecodeError::LengthMismatch))
        ));
        Ok(())
    }

    #[test]
    fn dispatch_rejects_truncated_spatial_differencing_descriptors()
    -> Result<(), Box<dyn std::error::Error>> {
        // Section 5: template 5.3, first-order spatial differencing with
        // two-octet descriptors. The three-byte Section 7 payload is one byte
        // short of the four bytes required for two initial values and the
        // overall minimum difference.
        let mut sect5 = vec![0; 49];
        sect5[..4].copy_from_slice(&49u32.to_be_bytes());
        sect5[4] = 5;
        sect5[5..9].copy_from_slice(&1u32.to_be_bytes());
        sect5[9..11].copy_from_slice(&3u16.to_be_bytes());
        sect5[19] = 1; // Bits per group reference.
        sect5[21] = 1; // General group splitting.
        sect5[31..35].copy_from_slice(&1u32.to_be_bytes());
        sect5[36] = 1; // Bits per group width.
        sect5[41] = 1; // Group length increment.
        sect5[42..46].copy_from_slice(&1u32.to_be_bytes());
        sect5[46] = 1; // Bits per scaled group length.
        sect5[47] = 1; // First-order spatial differencing.
        sect5[48] = 2; // Two octets per extra descriptor.
        let sect6 = vec![0, 0, 0, 6, 6, 255]; // No bitmap.
        let sect7 = vec![0, 0, 0, 8, 7, 0, 0, 0]; // Three descriptor bytes.
        let decoder = Grib2SubmessageDecoder::new(1, sect5, sect6, sect7)?;

        assert!(matches!(
            decoder.dispatch(),
            Err(crate::GribError::DecodeError(DecodeError::LengthMismatch))
        ));
        Ok(())
    }
}
