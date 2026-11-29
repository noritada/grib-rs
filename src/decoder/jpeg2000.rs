// This `use` is for the dependencies in `Cargo.toml`, not for the Rust code; it
// is intended to explicitly mark and consume unused dependencies defined in
// `Cargo.toml` and does not affect the rest of the code in this module.
#[cfg(all(
    feature = "jpeg2000-unpack-with-hayro",
    feature = "jpeg2000-unpack-with-openjpeg",
    not(test)
))]
use openjpeg_sys as _;

use crate::{
    Grib2GpvUnpack,
    decoder::{DecodeError, Grib2SubmessageDecoder, simple::*, stream::FixedValueIterator},
};

pub(crate) struct Jpeg2000<'d>(
    pub(crate) &'d Grib2SubmessageDecoder,
    pub(crate) &'d crate::def::grib2::template::Template5_40,
);

impl<'d> Grib2GpvUnpack for Jpeg2000<'d> {
    type Iter<'a>
        = SimplePackingDecoder<ImageIntoIter>
    where
        Self: 'a;

    fn iter<'a>(&'a self) -> Result<Self::Iter<'a>, DecodeError> {
        let Self(target, template) = self;
        super::orig_field_type_is_supported(template.orig_field_type.0)?;

        if template.simple.num_bits == 0 {
            // Tested with the World Aviation Forecast System (WAFS) GRIV files from the repo: https://aviationweather.gov/wifs/api.html
            // See #111 and #113.
            let decoder = SimplePackingDecoder::ZeroLength(FixedValueIterator::new(
                template.simple.zero_bit_reference_value(),
                target.num_encoded_points(),
            ));
            return Ok(decoder);
        };

        let unpacked = decode_j2k(
            target.sect7_payload(),
            target.num_encoded_points(),
            target
                .limits
                .as_ref()
                .and_then(|limits| limits.max_grid_points_decoded),
            target
                .limits
                .as_ref()
                .and_then(|limits| limits.max_tiles_decoded),
        )?;
        let decoder = NonZeroSimplePackingDecoder::new(unpacked, &template.simple);
        Ok(SimplePackingDecoder::NonZeroLength(decoder))
    }
}

#[cfg(feature = "jpeg2000-unpack-with-hayro")]
pub(crate) type ImageIntoIter = std::vec::IntoIter<i32>;
#[cfg(all(
    not(feature = "jpeg2000-unpack-with-hayro"),
    feature = "jpeg2000-unpack-with-openjpeg"
))]
pub(crate) type ImageIntoIter = openjpeg::ImageIntoIter;

#[cfg(feature = "jpeg2000-unpack-with-hayro")]
fn decode_j2k(
    bytes: &[u8],
    expected_samples: usize,
    max_samples: Option<u32>,
    max_tiles: Option<u32>,
) -> Result<ImageIntoIter, DecodeError> {
    hayro::decode_j2k(bytes, expected_samples, max_samples, max_tiles)
}

#[cfg(all(
    not(feature = "jpeg2000-unpack-with-hayro"),
    feature = "jpeg2000-unpack-with-openjpeg"
))]
fn decode_j2k(
    bytes: &[u8],
    expected_samples: usize,
    _max_samples: Option<u32>,
    _max_tiles: Option<u32>,
) -> Result<ImageIntoIter, DecodeError> {
    let decoded = openjpeg::decode_j2k(bytes)?;
    let (decoded_samples, _) = decoded.size_hint();
    if decoded_samples != expected_samples {
        return Err(DecodeError::from(format!(
            "JPEG 2000 image has {decoded_samples} samples, expected {expected_samples}"
        )));
    }
    Ok(decoded)
}

#[cfg(test)]
mod tests {
    use std::{fs::File, io::BufReader};

    use super::*;

    #[test]
    #[cfg(all(
        feature = "jpeg2000-unpack-with-hayro",
        feature = "jpeg2000-unpack-with-openjpeg"
    ))]
    fn hayro_has_priority_and_matches_openjpeg() -> Result<(), Box<dyn std::error::Error>> {
        let f = File::open(crate::test_utils::data::grib2::CMC_GLB)?;
        let grib2 = crate::from_reader(BufReader::new(f))?;
        let (_index, submessage) = grib2.iter().next().ok_or("GRIB file has no submessages")?;
        let decoder = crate::Grib2SubmessageDecoder::from(submessage)?;
        let payload = decoder.sect7_payload();
        let expected_samples = decoder.num_encoded_points();

        let openjpeg = openjpeg::decode_j2k(payload)
            .map_err(|err| format!("{err:?}"))?
            .collect::<Vec<_>>();
        let hayro = hayro::decode_j2k(payload, expected_samples, None, None)
            .map_err(|err| format!("{err:?}"))?
            .collect::<Vec<_>>();
        let selected: hayro::ImageIntoIter =
            decode_j2k(payload, expected_samples, None, None).map_err(|err| format!("{err:?}"))?;

        assert_eq!(hayro, openjpeg);
        assert_eq!(selected.collect::<Vec<_>>(), hayro);
        Ok(())
    }

    #[test]
    #[cfg(all(
        feature = "jpeg2000-unpack-with-hayro",
        feature = "jpeg2000-unpack-with-openjpeg"
    ))]
    fn hayro_decodes_gfs_wave_wide_codestream_like_openjpeg()
    -> Result<(), Box<dyn std::error::Error>> {
        let file = File::open(crate::test_utils::data::grib2::NOAA_GFS_WAVE_HTSGW)?;
        let grib2 = crate::from_reader(BufReader::new(file))?;
        let (_, submessage) = grib2.iter().next().ok_or("GRIB file has no submessages")?;
        let decoder = crate::Grib2SubmessageDecoder::from(submessage)?;
        let payload = decoder.sect7_payload();

        let openjpeg = openjpeg::decode_j2k(payload)
            .map_err(|error| format!("{error:?}"))?
            .collect::<Vec<_>>();
        let hayro = hayro::decode_j2k(payload, decoder.num_encoded_points(), None, None)
            .map_err(|error| format!("{error:?}"))?
            .collect::<Vec<_>>();

        assert_eq!(hayro.len(), 546_583);
        assert_eq!(hayro, openjpeg);
        assert_eq!(decoder.dispatch()?.count(), 876_960);
        Ok(())
    }

    #[test]
    #[cfg(feature = "jpeg2000-unpack-with-hayro")]
    fn hayro_uses_decoder_sample_limit() -> Result<(), Box<dyn std::error::Error>> {
        let file = File::open(crate::test_utils::data::grib2::NOAA_GFS_WAVE_HTSGW)?;
        let grib2 = crate::from_reader(BufReader::new(file))?;
        let (_, submessage) = grib2.iter().next().ok_or("GRIB file has no submessages")?;
        let decoder = crate::Grib2SubmessageDecoder::from(submessage)?;
        let samples = u32::try_from(decoder.num_encoded_points())?;
        let decoder = decoder.with_limits(crate::decoder::DecodeLimits {
            max_grid_points_decoded: Some(samples - 1),
            ..Default::default()
        });
        let error = match decoder.dispatch() {
            Err(error) => error,
            Ok(_) => panic!("decoding exceeded the configured sample limit"),
        };
        assert!(
            error
                .to_string()
                .contains(&format!("maximum is {}", samples - 1))
        );

        let decoder = decoder.with_limits(crate::decoder::DecodeLimits {
            max_grid_points_decoded: Some(samples),
            ..Default::default()
        });
        assert_eq!(decoder.dispatch()?.count(), 876_960);
        Ok(())
    }

    #[test]
    #[cfg(feature = "jpeg2000-unpack-with-hayro")]
    fn hayro_uses_decoder_tile_limit() -> Result<(), Box<dyn std::error::Error>> {
        let file = File::open(crate::test_utils::data::grib2::NOAA_GFS_WAVE_HTSGW)?;
        let grib2 = crate::from_reader(BufReader::new(file))?;
        let (_, submessage) = grib2.iter().next().ok_or("GRIB file has no submessages")?;
        let decoder = crate::Grib2SubmessageDecoder::from(submessage)?;
        let decoder = decoder.with_limits(crate::decoder::DecodeLimits {
            max_tiles_decoded: Some(0),
            ..Default::default()
        });
        let error = match decoder.dispatch() {
            Err(error) => error,
            Ok(_) => panic!("decoding exceeded the configured tile limit"),
        };
        assert!(error.to_string().contains("tiles, maximum is 0"));

        let decoder = decoder.with_limits(crate::decoder::DecodeLimits {
            max_tiles_decoded: Some(1),
            ..Default::default()
        });
        assert_eq!(decoder.dispatch()?.count(), 876_960);
        Ok(())
    }

    #[test]
    fn jpeg2000_rejects_gfs_wave_with_mismatched_encoded_point_count()
    -> Result<(), Box<dyn std::error::Error>> {
        let file = File::open(crate::test_utils::data::grib2::NOAA_GFS_WAVE_HTSGW)?;
        let grib2 = crate::from_reader(BufReader::new(file))?;
        let (_, submessage) = grib2.iter().next().ok_or("GRIB file has no submessages")?;
        let decoder = crate::Grib2SubmessageDecoder::from(submessage)?;

        assert!(
            decode_j2k(
                decoder.sect7_payload(),
                decoder.num_encoded_points() - 1,
                None,
                None,
            )
            .is_err()
        );
        Ok(())
    }

    #[test]
    #[cfg(feature = "jpeg2000-unpack-with-openjpeg")]
    fn openjpeg_iterator_reports_remaining_samples() -> Result<(), Box<dyn std::error::Error>> {
        let file = File::open(crate::test_utils::data::grib2::CMC_GLB)?;
        let grib2 = crate::from_reader(BufReader::new(file))?;
        let (_, submessage) = grib2.iter().next().ok_or("GRIB file has no submessages")?;
        let decoder = crate::Grib2SubmessageDecoder::from(submessage)?;
        let count = decoder.num_encoded_points();
        let mut decoded =
            openjpeg::decode_j2k(decoder.sect7_payload()).map_err(crate::GribError::from)?;

        assert_eq!(decoded.size_hint(), (count, Some(count)));
        assert!(decoded.next().is_some());
        assert_eq!(decoded.size_hint(), (count - 1, Some(count - 1)));
        assert!(decoded.nth(count - 2).is_some());
        assert_eq!(decoded.size_hint(), (0, Some(0)));
        assert_eq!(decoded.next(), None);
        Ok(())
    }

    #[test]
    fn jpeg2000_rejects_empty_codestream() {
        assert!(decode_j2k(&[], 1, None, None).is_err());
    }

    #[test]
    #[cfg(feature = "jpeg2000-unpack-with-hayro")]
    fn hayro_rejects_codestream_without_end_marker() -> Result<(), Box<dyn std::error::Error>> {
        let file = File::open(crate::test_utils::data::grib2::NOAA_GFS_WAVE_HTSGW)?;
        let grib2 = crate::from_reader(BufReader::new(file))?;
        let (_, submessage) = grib2.iter().next().ok_or("GRIB file has no submessages")?;
        let decoder = crate::Grib2SubmessageDecoder::from(submessage)?;
        let payload = decoder
            .sect7_payload()
            .strip_suffix(&[0xff, 0xd9])
            .ok_or("JPEG 2000 fixture has no end-of-codestream marker")?;

        assert!(decode_j2k(payload, decoder.num_encoded_points(), None, None).is_err());
        Ok(())
    }
}

#[cfg(feature = "jpeg2000-unpack-with-hayro")]
mod hayro;
#[cfg(all(
    feature = "jpeg2000-unpack-with-openjpeg",
    any(not(feature = "jpeg2000-unpack-with-hayro"), test)
))]
mod openjpeg;
