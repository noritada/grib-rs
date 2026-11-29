use crate::{
    Grib2GpvUnpack,
    decoder::{DecodeError, Grib2SubmessageDecoder, stream::NBitwiseIterator},
};

pub(crate) struct RunLength<'d>(
    pub(crate) &'d Grib2SubmessageDecoder,
    pub(crate) &'d crate::def::grib2::template::Template5_200,
);

impl<'d> Grib2GpvUnpack for RunLength<'d> {
    type Iter<'a>
        = std::vec::IntoIter<f32>
    where
        Self: 'a;

    fn iter<'a>(&'a self) -> Result<Self::Iter<'a>, DecodeError> {
        let Self(target, template) = self;

        let mut level_map = Vec::with_capacity(template.level_vals.len() + 1);
        level_map.push(f32::NAN);
        let factor = 10_f32.powi(-i32::from(template.dec));
        level_map.extend(
            template
                .level_vals
                .iter()
                .map(|val| f32::from(*val) * factor),
        );

        let decoded_levels = rleunpack(
            target.sect7_payload(),
            template.num_bits,
            template.max_val,
            Some(target.num_encoded_points()),
        )?;

        let level_to_value = |level: &u16| -> Result<f32, DecodeError> {
            let index: usize = (*level).into();
            level_map
                .get(index)
                .copied()
                .ok_or(DecodeError::from(format!("invalid level value: {level}")))
        };

        let decoded: Result<Vec<_>, _> = (*decoded_levels).iter().map(level_to_value).collect();
        Ok(decoded?.into_iter())
    }
}

// Since maxv is represented as a 16-bit integer, values are 16 bits or less.
fn rleunpack(
    input: &[u8],
    num_bits: u8,
    max_val: u16,
    expected_len: Option<usize>,
) -> Result<Box<[u16]>, DecodeError> {
    let mut out_buf = match expected_len {
        Some(sz) => Vec::with_capacity(sz),
        None => Vec::new(),
    };

    let rlbase = max_val + 1;
    let lngu: usize = ((1u16 << num_bits) - rlbase).into();
    let mut cached = None;
    let mut exp: usize = 1;
    let iter = NBitwiseIterator::new(input, usize::from(num_bits));

    for value in iter {
        let value = value as u16;
        if rlbase > value {
            out_buf.push(value);
            cached = Some(value);
            exp = 1;
        } else {
            let prev = cached.ok_or(DecodeError::from("invalid first value"))?;
            let length: usize = ((value - rlbase) as usize) * exp;
            out_buf.append(&mut vec![prev; length]);
            exp *= lngu;
        }
    }

    if let Some(len) = expected_len
        && len != out_buf.len()
    {
        return Err(DecodeError::LengthMismatch);
    }

    Ok(out_buf.into_boxed_slice())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GribError;

    // This test data is based on 4-bit numbers of sample data
    // provided in JMBSC's document available in the following URL:
    // http://www.jmbsc.or.jp/jp/online/joho-sample/Run-Length_Encoding.pdf
    #[test]
    fn decode_data_with_run_length_encoding() {
        let input: Vec<u8> = vec![3, 9, 12, 6, 4, 15, 2, 1, 0, 13, 12, 2, 3];
        let output: Vec<u16> = vec![
            3, 9, 9, 6, 4, 4, 4, 4, 4, 2, 1, 0, 0, 0, 0, 0, 0, 0, 0, 2, 3,
        ];
        let input: Vec<u8> = input.iter().map(|n| n + 240).collect();
        let output: Vec<u16> = output.iter().map(|n| n + 240).collect();

        assert_eq!(
            rleunpack(&input, 8, 250, Some(21)),
            Ok(output.into_boxed_slice())
        );
    }

    #[test]
    fn decode_data_with_run_length_encoding_with_multibyte_length() {
        let input: Vec<u8> = vec![0x00, 0x14, 0x1c];
        let output: Vec<u16> = vec![0; 6065];

        assert_eq!(rleunpack(&input, 8, 3, None), Ok(output.into_boxed_slice()));
    }

    fn run_length_decoder(
        points: u8,
        max_val: u8,
        data: &[u8],
    ) -> Result<Grib2SubmessageDecoder, GribError> {
        let mut sect5 = vec![0, 0, 0, 21, 5, 0, 0, 0, points, 0, 200];
        sect5.extend_from_slice(&[8, 0, max_val, 0, 2, 1, 0, 125, 0, 250]);
        let sect6 = vec![0, 0, 0, 6, 6, 255];
        let mut sect7 = ((5 + data.len()) as u32).to_be_bytes().to_vec();
        sect7.push(7);
        sect7.extend_from_slice(data);
        Grib2SubmessageDecoder::new(usize::from(points), sect5, sect6, sect7)
    }

    #[test]
    fn decode_run_length_applies_decimal_scale() -> Result<(), GribError> {
        let decoder = run_length_decoder(2, 2, &[1, 2])?;
        let values = decoder.dispatch()?.collect::<Vec<_>>();

        assert_eq!(values, [12.5, 25.0]);
        Ok(())
    }

    #[test]
    fn decode_run_length_accepts_zero_repeat_count() {
        let actual = rleunpack(&[1, 2], 8, 1, Some(1));

        assert_eq!(actual.as_deref(), Ok(&[1][..]));
    }

    #[test]
    fn decode_run_length_rejects_initial_repeat() {
        assert!(rleunpack(&[2], 8, 1, None).is_err());
    }

    #[test]
    fn decode_run_length_rejects_wrong_point_count() {
        assert_eq!(
            rleunpack(&[1], 8, 1, Some(2)),
            Err(DecodeError::LengthMismatch)
        );
    }

    #[test]
    fn decode_run_length_rejects_unknown_level() -> Result<(), GribError> {
        let decoder = run_length_decoder(1, 3, &[3])?;

        assert!(matches!(decoder.dispatch(), Err(GribError::DecodeError(_))));
        Ok(())
    }
}
