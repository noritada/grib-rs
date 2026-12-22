use crate::{Grib2SubmessageDecoder, test_utils};

#[test]
fn decoded_values_stop_at_declared_point_count() -> Result<(), Box<dyn std::error::Error>> {
    for (num_bits, payload, expected) in [
        (0, &[][..], [0.0, 0.0, 0.0]),
        (8, &[1, 2, 3][..], [1.0, 2.0, 3.0]),
    ] {
        let mut sect5 = vec![0, 0, 0, 21, 5, 0, 0, 0, 3, 0, 0];
        sect5.extend_from_slice(&[0; 10]);
        sect5[19] = num_bits;
        let sect6 = vec![0, 0, 0, 6, 6, 255];
        let mut sect7 = ((payload.len() + 5) as u32).to_be_bytes().to_vec();
        sect7.push(7);
        sect7.extend_from_slice(payload);

        let decoder = Grib2SubmessageDecoder::new(3, sect5, sect6, sect7)?;
        assert_eq!(decoder.dispatch()?.take(4).collect::<Vec<_>>(), expected);
    }
    Ok(())
}

#[test]
fn decoder_rejects_wrong_section_number_and_length() {
    let mut sect5 = vec![0, 0, 0, 21, 5, 0, 0, 0, 1, 0, 0];
    sect5.extend_from_slice(&[0; 10]);
    let sect6 = vec![0, 0, 0, 6, 6, 255];
    let sect7 = vec![0, 0, 0, 5, 7];

    for invalid in [[0, 0, 0, 6, 7, 255], [0, 0, 0, 7, 6, 255]] {
        assert!(
            Grib2SubmessageDecoder::new(1, sect5.clone(), invalid.to_vec(), sect7.clone()).is_err()
        );
    }
    assert!(
        Grib2SubmessageDecoder::new(1, sect5.clone(), sect6.clone(), vec![0, 0, 0, 5, 6]).is_err()
    );
    assert!(Grib2SubmessageDecoder::new(1, sect5, sect6, vec![0, 0, 0, 6, 7]).is_err());
}

#[test]
fn decoder_rejects_nonfloating_original_field() -> Result<(), crate::GribError> {
    let mut sect5 = vec![0, 0, 0, 21, 5, 0, 0, 0, 1, 0, 0];
    sect5.extend_from_slice(&[0; 10]);
    sect5[20] = 1;
    let decoder =
        Grib2SubmessageDecoder::new(1, sect5, vec![0, 0, 0, 6, 6, 255], vec![0, 0, 0, 5, 7])?;

    assert!(decoder.dispatch().is_err());
    Ok(())
}

macro_rules! test_decoder_constructor_input {
    ($(($name:ident, $sect5_bytes:expr, $sect6_bytes:expr, $sect7_bytes:expr $(,)?)),* $(,)?) => ($(
        #[test]
        fn $name() {
            assert!(
                Grib2SubmessageDecoder::new(9, $sect5_bytes, $sect6_bytes, $sect7_bytes).is_err(),
            );
        }
    )*);
}

test_decoder_constructor_input! {
    (
        decoder_constructor_rejects_undersized_section5_slice,
        vec![0x00, 0x00, 0x00, 0x04],
        vec![0x00, 0x00, 0x00, 0x06, 0x06, 0xff],
        vec![0x00, 0x00, 0x00, 0x05, 0x07],
    ),
    (
        decoder_constructor_rejects_undersized_section6_slice,
        vec![
            0x00, 0x00, 0x00, 0x15, 0x05, 0x00, 0x00, 0x00, 0x09, 0x00, 0x00, 0x40, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00,
        ],
        vec![0x00, 0x00, 0x00, 0x04],
        vec![0x00, 0x00, 0x00, 0x05, 0x07],
    ),
    (
        decoder_constructor_rejects_undersized_section7_slice,
        vec![
            0x00, 0x00, 0x00, 0x15, 0x05, 0x00, 0x00, 0x00, 0x09, 0x00, 0x00, 0x40, 0x00, 0x00,
            0x00, 0x00, 0x00, 0x00, 0x00, 0x04, 0x00,
        ],
        vec![0x00, 0x00, 0x00, 0x06, 0x06, 0xff],
        vec![0x00, 0x00, 0x00, 0x04],
    ),
}

const SECTION5_FOR_BITMAP_ABSENCE_TESTS: [u8; 21] = [
    0, 0, 0, 21, 5, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
];
const SECTION6_FOR_BITMAP_ABSENCE_TESTS: [u8; 6] = [0, 0, 0, 6, 6, 0xff];
const SECTION7_FOR_BITMAP_ABSENCE_TESTS: [u8; 5] = [0, 0, 0, 5, 7];

#[test]
fn absent_bitmap_is_not_materialized() -> Result<(), Box<dyn std::error::Error>> {
    let decoder = Grib2SubmessageDecoder::new(
        1,
        SECTION5_FOR_BITMAP_ABSENCE_TESTS.to_vec(),
        SECTION6_FOR_BITMAP_ABSENCE_TESTS.to_vec(),
        SECTION7_FOR_BITMAP_ABSENCE_TESTS.to_vec(),
    )?;
    assert_eq!(decoder.sect6_bytes, SECTION6_FOR_BITMAP_ABSENCE_TESTS);
    assert_eq!(decoder.dispatch()?.collect::<Vec<_>>(), [0.0]);
    Ok(())
}

#[test]
fn absent_bitmap_rejects_mismatched_counts() -> Result<(), Box<dyn std::error::Error>> {
    let decoder = Grib2SubmessageDecoder::new(
        2,
        SECTION5_FOR_BITMAP_ABSENCE_TESTS.to_vec(),
        SECTION6_FOR_BITMAP_ABSENCE_TESTS.to_vec(),
        SECTION7_FOR_BITMAP_ABSENCE_TESTS.to_vec(),
    )?;
    assert!(matches!(
        decoder.dispatch(),
        Err(super::GribError::DecodeError(
            super::DecodeError::LengthMismatch
        ))
    ));
    Ok(())
}

macro_rules! test_operation_with_data_without_nan_values {
    (
        $(
            $(#[$meta:meta])*
            ($name:ident, $input:expr, $message_index:expr, $expected:expr $(,)?)
        ),*
        $(,)?
    ) => ($(
        $(#[$meta])*
        #[test]
        fn $name() -> Result<(), Box<dyn std::error::Error>> {
            let buf = crate::test_utils::decompress_to_vec($input)?;

            let cursor = std::io::Cursor::new(buf);
            let grib2 = crate::from_reader(cursor)?;
            let (_index, submessage) = grib2
                .iter()
                .find(|(index, _submessage)| *index == $message_index)
                .ok_or_else(|| "message is not found")?;
            let decoder = Grib2SubmessageDecoder::from(submessage)?;
            let actual = decoder.dispatch()?.collect::<Vec<_>>();

            let expected = crate::test_utils::decompress_to_vec($expected)?
                .chunks(4)
                .map(|quad| f32::from_le_bytes(quad.try_into().unwrap())) // should be safely unwrapped
                .collect::<Vec<_>>();
            assert_eq!(actual, expected);

            Ok(())
        }
    )*);
}

test_operation_with_data_without_nan_values! {
    (
        decoding_simple_packing,
        test_utils::data::grib2::JMA_KOUSA,
        (0, 3),
        test_utils::data::flat_binary::JMA_KOUSA_LE,
    ),
    (
        decoding_complex_packing_with_num_descriptor_octet_being_1,
        test_utils::data::grib2::NOAA_GDAS_12,
        (0, 0),
        test_utils::data::flat_binary::NOAA_GDAS_12_LE,
    ),
    (
        decoding_complex_packing_with_num_descriptor_octet_being_2,
        test_utils::data::grib2::JMA_MEPS,
        (0, 2),
        test_utils::data::flat_binary::JMA_MEPS_LE,
    ),
    (
        decoding_complex_packing_where_nbit_is_zero,
        test_utils::data::grib2::NOAA_GDAS_46,
        (0, 0),
        test_utils::data::flat_binary::NOAA_GDAS_46_LE,
    ),
    #[cfg(feature = "png-unpack-with-png-crate")]
    (
        decoding_png_packing_with_num_bits_being_8,
        test_utils::data::grib2::NOAA_MRMS_PRECIP_FLAG,
        (0, 0),
        test_utils::data::flat_binary::NOAA_MRMS_PRECIP_FLAG_LE,
    ),
    #[cfg(feature = "png-unpack-with-png-crate")]
    (
        decoding_png_packing_with_num_bits_being_16,
        test_utils::data::grib2::NOAA_MRMS_REFLECTIVITY,
        (0, 0),
        test_utils::data::flat_binary::NOAA_MRMS_REFLECTIVITY_LE,
    ),
    #[cfg(any(
        feature = "ccsds-unpack-with-libaec",
        feature = "ccsds-unpack-with-rust-aec"
    ))]
    (
        decoding_ccsds_compression,
        test_utils::data::grib2::ECMWF_REALTIME_OPER_FC_0,
        (0, 0),
        test_utils::data::flat_binary::ECMWF_REALTIME_OPER_FC_0_LE,
    ),
    #[cfg(any(
        feature = "ccsds-unpack-with-libaec",
        feature = "ccsds-unpack-with-rust-aec"
    ))]
    (
        decoding_ccsds_compression_where_num_bits_is_multiple_of_eight,
        test_utils::data::grib2::ECMWF_REALTIME_OPER_FC_89,
        (0, 0),
        test_utils::data::flat_binary::ECMWF_REALTIME_OPER_FC_89_LE,
    ),
}

macro_rules! test_operation_with_data_with_nan_values {
    (
        $(
            $(#[$meta:meta])*
            ($name:ident, $input:expr, $message_index:expr, $expected:expr $(,)?)
        ),*
        $(,)?
    ) => ($(
        $(#[$meta])*
        #[test]
        fn $name() -> Result<(), Box<dyn std::error::Error>> {
            let buf = crate::test_utils::decompress_to_vec($input)?;

            let cursor = std::io::Cursor::new(buf);
            let grib2 = crate::from_reader(cursor)?;
            let (_index, submessage) = grib2
                .iter()
                .find(|(index, _submessage)| *index == $message_index)
                .ok_or_else(|| "message is not found")?;
            let decoder = Grib2SubmessageDecoder::from(submessage)?;
            let actual = decoder.dispatch()?.collect::<Vec<_>>();

            let expected = crate::test_utils::decompress_to_vec($expected)?
                .chunks(4)
                .map(|b| match b {
                    [0x9a, 0xd1, 0x58, 0x62] => [0x00, 0x00, 0xc0, 0x7f],
                    b => b.try_into().unwrap(),
                })
                .map(|quad| f32::from_le_bytes(quad.try_into().unwrap())) // should be safely unwrapped
                .collect::<Vec<_>>();
            assert_eq!(actual.len(), expected.len());
            let all_matched = actual
                .iter()
                .zip(expected.iter())
                .all(|(a, e)| (a.is_nan() && e.is_nan()) || a == e);
            assert!(all_matched, "vectors differ");

            Ok(())
        }
    )*);
}

test_operation_with_data_with_nan_values! {
    (
        decoding_run_length_packing,
        test_utils::data::grib2::JMA_TORNADO_NOWCAST,
        (0, 3),
        test_utils::data::flat_binary::JMA_TORNADO_NOWCAST_LE,
    ),
    (
        decoding_simple_packing_with_bitmap,
        test_utils::data::grib2::JMA_MSMGUID,
        (0, 0),
        test_utils::data::flat_binary::JMA_MSMGUID_LE,
    ),
    (
        decoding_complex_packing_with_first_order_spatial_differencing,
        test_utils::data::grib2::NCMRWF_WIND_SOLAR,
        (0, 0),
        test_utils::data::flat_binary::NCMRWF_WIND_SOLAR_LE,
    ),
    (
        decoding_complex_packing_without_spatial_differencing,
        test_utils::data::grib2::NOAA_NDFD_CRITFIREO,
        (0, 0),
        test_utils::data::flat_binary::NOAA_NDFD_CRITFIREO_0_LE,
    ),
    (
        decoding_complex_packing_without_spatial_differencing_when_nbit_is_zero,
        test_utils::data::grib2::NOAA_NDFD_CRITFIREO,
        (1, 0),
        test_utils::data::flat_binary::NOAA_NDFD_CRITFIREO_1_LE,
    ),
    (
        decoding_complex_packing_with_missing_value_management,
        test_utils::data::grib2::NOAA_NDFD_MINRH,
        (0, 0),
        test_utils::data::flat_binary::NOAA_NDFD_MINRH_0_LE,
    ),
}

// Compares integer values encoded using simple packing since there are some
// differences between float values from gribber and wgrib2.
macro_rules! test_operation_with_data_without_nan_values_compared_using_simple_packing {
    (
        $(
            $(#[$meta:meta])*
            (
                $name:ident,
                $input:expr,
                $message_index:expr,
                $ref_val:expr,
                $exp:expr,
                $dig:expr,
                $expected:expr $(,)?
            )
        ),*
        $(,)?
    ) => ($(
        $(#[$meta])*
        #[test]
        fn $name() -> Result<(), Box<dyn std::error::Error>> {
            let buf = crate::test_utils::decompress_to_vec($input)?;

            let cursor = std::io::Cursor::new(buf);
            let grib2 = crate::from_reader(cursor)?;
            let (_index, submessage) = grib2
                .iter()
                .find(|(index, _submessage)| *index == $message_index)
                .ok_or_else(|| "message is not found")?;
            let decoder = Grib2SubmessageDecoder::from(submessage)?;
            let actual = decoder.dispatch()?.collect::<Vec<_>>();

            let ref_val = $ref_val;
            let exp: i16 = $exp;
            let dig: i16 = $dig;
            let expected = crate::test_utils::decompress_to_vec($expected)?;
            let expected = test_utils::encode_le_bytes_using_simple_packing(expected, ref_val, exp, dig);
            let actual = test_utils::encode_using_simple_packing(actual, ref_val, exp, dig);
            assert_eq!(actual, expected);

            Ok(())
        }
    )*);
}

test_operation_with_data_without_nan_values_compared_using_simple_packing! {
    #[cfg(any(
        feature = "jpeg2000-unpack-with-hayro",
        feature = "jpeg2000-unpack-with-openjpeg"
    ))]
    (
        decoding_jpeg2000_code_stream,
        test_utils::data::grib2::CMC_GLB,
        (0, 0),
        f32::from_be_bytes([0x45, 0x0e, 0xcc, 0x05]),
        -2,
        1,
        test_utils::data::flat_binary::CMC_GLB_LE,
    ),
    (
        decoding_complex_packing_with_num_descriptor_octet_being_3,
        test_utils::data::grib2::NOAA_GDAS_0_10,
        (1, 0),
        f32::from_be_bytes([0x00, 0x00, 0x00, 0x00]),
        1,
        8,
        test_utils::data::flat_binary::NOAA_GDAS_1_LE,
    ),
    (
        decoding_complex_packing_with_3_byte_spatial_differencing_extra_descriptors_starting_from_0x80,
        test_utils::data::grib2::NOAA_GDAS_0_10,
        (0, 0),
        f32::from_be_bytes([0x49, 0x67, 0xe7, 0xdf]),
        1,
        1,
        test_utils::data::flat_binary::NOAA_GDAS_0_LE,
    ),
    (
        decoding_second_order_spatial_differencing_with_unsigned_first_values,
        test_utils::data::grib2::NOAA_GFS_UGRD_70,
        (0, 0),
        f32::from_be_bytes([0xc3, 0x81, 0xab, 0x6f]),
        0,
        1,
        test_utils::data::flat_binary::NOAA_GFS_UGRD_70_LE,
    ),
    (
        decoding_complex_packing_with_zero_width_groups,
        test_utils::data::grib2::NOAA_GDAS_0_10,
        (2, 0),
        f32::from_be_bytes([0x00, 0x00, 0x00, 0x00]),
        3,
        9,
        test_utils::data::flat_binary::NOAA_GDAS_2_LE,
    ),
    #[cfg(feature = "png-unpack-with-png-crate")]
    (
        decoding_png_packing_with_num_bits_being_24,
        test_utils::data::grib2::NOAA_MRMS_MERGED_RHO_HV,
        (0, 0),
        f32::from_be_bytes([0xc7, 0xc3, 0x1e, 0x00]),
        0,
        2,
        test_utils::data::flat_binary::NOAA_MRMS_MERGED_RHO_HV_LE,
    ),
}
