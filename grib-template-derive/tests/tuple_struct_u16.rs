use grib_template_helpers::{DocOverrides, Dump, TryFromSlice, WriteToBuffer};

#[derive(
    Debug,
    PartialEq,
    Eq,
    Clone,
    Copy,
    grib_template_derive::TryFromSlice,
    grib_template_derive::WriteToBuffer,
    grib_template_derive::Dump,
)]
struct TemplateNumber(
    /// Template number
    u16,
);

impl From<TemplateNumber> for u64 {
    fn from(value: TemplateNumber) -> Self {
        u64::from(value.0)
    }
}

#[derive(
    Debug, PartialEq, grib_template_derive::TryFromSlice, grib_template_derive::WriteToBuffer,
)]
struct Header {
    template_num: TemplateNumber,
    #[grib_template(variant = "template_num")]
    template: Template,
    trailing: u8,
}

#[derive(
    Debug, PartialEq, grib_template_derive::TryFromSlice, grib_template_derive::WriteToBuffer,
)]
#[repr(u16)]
enum Template {
    First(u8) = 0,
    Local(u8) = 50000,
}

const LOCAL_BYTES: [u8; 4] = [0xc3, 0x50, 7, 9];

fn local_header() -> Header {
    Header {
        template_num: TemplateNumber(50000),
        template: Template::Local(7),
        trailing: 9,
    }
}

#[test]
fn reads_local_template_and_trailing_field() -> Result<(), Box<dyn std::error::Error>> {
    let mut pos = 0;
    assert_eq!(
        Header::try_from_slice(&LOCAL_BYTES, &mut pos)?,
        local_header()
    );
    assert_eq!(pos, LOCAL_BYTES.len());
    Ok(())
}

#[test]
fn writes_local_template_and_trailing_field() -> Result<(), Box<dyn std::error::Error>> {
    let value = local_header();
    let mut output = [0; 4];
    assert_eq!(value.num_bytes_required(), 4);
    assert_eq!(value.write_to_buffer(&mut output)?, 4);
    assert_eq!(output, LOCAL_BYTES);
    Ok(())
}

#[test]
fn rejects_short_output_buffer() {
    assert!(local_header().write_to_buffer(&mut [0; 3]).is_err());
}

#[test]
fn dump_advances_by_two_octets() -> Result<(), Box<dyn std::error::Error>> {
    let mut output = Vec::new();
    let mut pos = 1;
    // Dump the wrapper and then a named field to verify octet advancement.
    TemplateNumber(50000).dump(
        &(),
        Some(&"template_num".into()),
        DocOverrides::empty(),
        &mut pos,
        &mut output,
    )?;
    grib_template_helpers::DumpField::dump_field(
        &9u8,
        &(),
        "trailing",
        None,
        None,
        DocOverrides::empty(),
        &mut pos,
        &mut output,
    )?;
    assert_eq!(
        String::from_utf8(output)?,
        "1-2       template_num = 50000  // Template number\n3         trailing = 9\n"
    );
    assert_eq!(pos, 4);

    Ok(())
}

#[test]
fn unknown_discriminant_consumes_only_template_number() {
    let mut pos = 0;
    assert_eq!(
        Header::try_from_slice(&[0, 1, 7, 9], &mut pos),
        Err("unknown enum discriminant")
    );
    assert_eq!(pos, 2);
}

#[test]
fn rejects_truncated_template_number() {
    assert!(Header::try_from_slice(&[0xc3], &mut 0).is_err());
}

#[test]
fn reads_zero_discriminant() -> Result<(), Box<dyn std::error::Error>> {
    let mut pos = 0;
    assert_eq!(
        Header::try_from_slice(&[0, 0, 7, 9], &mut pos)?.template,
        Template::First(7)
    );
    Ok(())
}
