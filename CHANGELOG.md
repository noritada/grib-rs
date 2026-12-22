# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.21.2] 2026-12-22

### Security fixes

- Decoding untrusted GRIB2 data using complex packing, with or without spatial differencing, could exhaust memory.
  The decoder now checks that the sum of the group lengths matches the declared number of encoded points before decoding any group values. It also decodes group values incrementally, avoiding allocation of an array for the entire group.
  ([GHSA-w22p-jvph-q9xf] (thanks @ucsurf and @amoutiers))

[GHSA-w22p-jvph-q9xf]: https://github.com/noritada/grib-rs/security/advisories/GHSA-w22p-jvph-q9xf

### Versions

```
grib 0.21.2
grib-cli 0.21.2
```

## [0.21.1] - 2026-12-18

### Enhancements

- Memory usage during decoding has been reduced for submessages without a bitmap by eliminating the allocation of a dummy bitmap.
  (PR #280 (thanks @amoutiers))
- The API reference now displays "notable trait" badges for `CodeTable`, `TryFromSlice`, `WriteToBuffer`, and `LatLons`, making their implementations easier to discover.
  These badges are available in documentation built with the nightly toolchain and `--cfg docsrs`.
  (PR #277)

### Fixes

- grib-template-helpers has been removed from the dependencies of grib-template-derive. The warning `` warning: unused dependency `grib-template-helpers` `` no longer appears when building grib-template-derive.

### Versions

```
grib 0.21.1
grib-cli 0.21.1
grib-template-derive 0.3.1
grib-template-helpers 0.3.1
```

## [0.21.0] - 2026-11-16

This release is an intermediate step toward a broader replacement of the code table and parameter access APIs.
It makes code table descriptions and missing parameter values available in dumps, with breaking changes mainly consisting of replacing code numbers with tuple structs and removing legacy APIs that already have replacements.

### Enhancements

- Dumps produced by `SubMessage::dump` and the CLI's `dump` command now display code number descriptions, including those from context-dependent Code Tables 4.1 and 4.2 and Common Code Tables C-0 and C-11.
  Missing GRIB2 parameter values are now marked as `[Missing]`, while flag values and code numbers with special meanings, such as the bit-map indicator, retain their table-specific interpretation.
  (PR #258, PR #260, PR #261, PR #262, PR #263, PR #265, PR #266, PR #267, PR #268)
- The new code table tuple structs implement the `CodeTable` trait, which provides access to code number descriptions and unit information through `code_description` and `code_unit`.
  (PR #261, PR #265, PR #266, PR #267, PR #275)

### Breaking changes

- Code numbers in section and template structs under `def::grib2` are now represented by tuple structs rather than primitive integers.
  Use the corresponding types under `def::grib2::table` when constructing these fields, and access their underlying numbers through `.0`.
  (PR #260, PR #266, PR #267)
- Flag tuple structs previously under `def::grib2::template::param_set` have been moved to `def::grib2::table`.
  Update imports and type paths accordingly.
  (PR #260)
- Legacy APIs have been removed in favor of their replacements:
  - Use the CLI's `dump` command instead of `list --dump`.
  - Use `SubMessage::dump` instead of `SubMessage::describe`.
  - Use `def::grib2::table::SpatialDifferencingOrder` instead of `codetables::grib2::Table5_6`.
  - Use `def::grib2::table::RefTimeSignificance` instead of `codetables::grib2::Table1_2`.
    The type of `TemporalRawInfo::ref_time_significance` has also changed accordingly.
  (PR #269)
- `Dump::dump` now takes a context argument; pass `&()` when no external information is needed.
  Handwritten implementations of `Dump` must also implement the `Dumpable` marker trait, which is implemented automatically by the derive macro.
  (PR #263, PR #268)
- Single-field `u8` tuple structs now dump their values as decimal numbers by default; use `#[dump(flag)]` to retain binary output.
  (PR #258)

#### Encoder behavior changes

- When all values are identical and simple packing uses zero bits per value, the encoder now always sets the decimal scale factor (`dec`) to zero and stores the original value as the reference value (`ref_val`), regardless of the requested decimal scale factor.
  This avoids differences in how ecCodes and wgrib2 decode constant fields with a nonzero decimal scale factor.
  (PR #274)

### Versions

```
grib 0.21.0
grib-cli 0.21.0
grib-template-derive 0.3.0
grib-template-helpers 0.3.0
```

## [0.20.4] - 2026-11-15

### Enhancements

- User-configurable resource guards can now be set for decoders.
  We recommend using this feature when writing applications that run in shared environments or in environments where data containing a large number of grid points may be input.
  For more details, please refer to the `DecodeLimits` documentation.
  (PR #273)

### Fixes

- Fixed an issue where GFS Wave GRIB2 data could not be decoded due to limitations in the Hayro JPEG 2000 backend.
  (#211 (thanks @amoutiers), PR #212 (thanks @amoutiers))
- Coordinate values are now rounded correctly when converted to microdegrees during the grid definition encoding process.
  (PR #272)

### Versions

```
grib 0.20.4
grib-cli 0.20.4
```

## [0.20.3] - 2026-11-03

### Enhancements to the CLI application `gribber`

- The CLI's `dump` command now allows you to dump all submessages contained in the specified file.
  (PR #264)
- The output of the CLI's `dump` command is now automatically sent to a pager.
  (PR #264)

### Fixes

- The warning ``warning: unused dependency `openjpeg-sys` ``, which used to appear depending on the build settings (which features were enabled), no longer appears.

### Versions

```
grib 0.20.3
grib-cli 0.20.3
```

## [0.20.2] - 2026-10-22

### Security fixes

This version fixes panic cases.

A panic does not necessarily cause denial of service. Depending on the application's panic handling and configured panic strategy (unwind or abort), a panic may interrupt a processing thread or terminate the process. This can become a denial-of-service vulnerability when an attacker can supply input to the affected operation and the resulting failure disrupts service for legitimate users. A failure confined to the attacker's request does not by itself establish service-wide denial of service; the impact depends on how the application isolates failures and maintains processing capacity.

The fixed panic mentioned above is as follows:

- A panic during decoding malformed GRIB2 data packed using complex packing.
  This panic does not occur with valid GRIB2 data.
  ([GHSA-57g2-8cj3-3v8g] (thanks @amoutiers))

[GHSA-57g2-8cj3-3v8g]: https://github.com/noritada/grib-rs/security/advisories/GHSA-57g2-8cj3-3v8g.md

### Versions

```
grib 0.20.2
grib-cli 0.20.2
```

## [0.20.1] - 2026-10-20

### Fixes

- Fixed incorrect decoded values in Template 5.3/7.3 (complex packing and spatial differencing) when the original (undifferenced) scaled values have their highest bit set.
  (PR #257 (thanks @LafeWessel))

### Versions

```
grib 0.20.1
grib-cli 0.20.1
```

## [0.20.0] - 2026-10-18

### Breaking changes

- The `percentile` field of `def::grib2::template::Template4_8`, which was added in v0.19.1, has been renamed to `time_interval`.
  (PR #255)

### New supports

- Reading, accessing, dumping, and writing section/template parameters:
  - Template 4.9, 4.10, 4.11, 4.12
    (#140, PR #256)

### Versions

```
grib 0.20.0
grib-cli 0.20.0
```

## [0.19.1] - 2026-10-10

### New supports

- Reading, accessing, dumping, and writing section/template parameters:
  - Template 4.8
    (#140, PR #251)

### Enhancements to helper crates

- The `Dump` trait provided by grib-template-helpers is now implemented by `Vec<T>`.
  (PR #251)

### Versions

```
grib 0.19.1
grib-cli 0.19.1
grib-template-derive 0.2.3
grib-template-helpers 0.2.2
```

## [0.19.0] - 2026-10-04

### Breaking changes

- `LatLons` and its coordinate iterators now return `(f64, f64)` instead of `(f32, f32)`.
  Coordinate calculations use double precision throughout.
  Downstream implementations and explicit coordinate type annotations must be updated.
  Decoded grid point values remain `f32`.
  (PR #249)
- The library now uses the built-in implementation for grid point coordinate
  computation by default.
  To use PROJ, explicitly enable the `gridpoints-proj` feature.
  (PR #250)
- A field named `k_0` has been added to `projection::StereParams`.
  Downstream struct literals must be updated to include this field.
  (PR #248)

### New supports

- Computation of grid point latitudes and longitudes:
  - Template 3.20 (polar stereographic)
    (A built-in implementation in pure Rust has been newly added. The implementation using OSGeo PROJ remains available through the `gridpoints-proj` feature.)
    (PR #248)

### Enhancements

- A pure Rust implementation of the stereographic projection has been added
  to the `projection` module.
  (PR #248)

### Versions

```
grib 0.19.0
grib-cli 0.19.0
```

## [0.18.6] - 2026-09-27
### Security fixes

This version fixes 3 types of panic cases.

A panic does not necessarily cause denial of service. Depending on the application's panic handling and configured panic strategy (unwind or abort), a panic may interrupt a processing thread or terminate the process. This can become a denial-of-service vulnerability when an attacker can supply input to the affected operation and the resulting failure disrupts service for legitimate users. A failure confined to the attacker's request does not by itself establish service-wide denial of service; the impact depends on how the application isolates failures and maintains processing capacity.

The 3 types of fixed panic mentioned above are as follows:

- A panic during deserialization when encountering an unrecognized template number.
  This panic occurs not only with invalid data but also with valid data for which the template is not supported.
  ([GHSA-6j96-629m-89w4] (thanks @amoutiers))
- A panic during reading forecast-time metadata from a truncated GRIB product definition.
  This panic does not occur with valid GRIB2 data.
  ([GHSA-m5w8-9hc6-j8x8] (thanks @amoutiers))
- A panic when short section buffers are passed to the decoder.
　　This panic does not occur with valid data, nor does it occur when constructing the decoder based on submessages.
  ([GHSA-v8g4-j727-859g] (thanks @amoutiers))

[GHSA-6j96-629m-89w4]: https://github.com/noritada/grib-rs/security/advisories/GHSA-6j96-629m-89w4
[GHSA-m5w8-9hc6-j8x8]: https://github.com/noritada/grib-rs/security/advisories/GHSA-m5w8-9hc6-j8x8
[GHSA-v8g4-j727-859g]: https://github.com/noritada/grib-rs/security/advisories/GHSA-v8g4-j727-859g

### Versions

```
grib 0.18.6
grib-cli 0.18.6
grib-template-derive 0.2.2
```

## [0.18.5] - 2026-09-12
### New supports

- Computation of grid point latitudes and longitudes:
  - Template 3.41 (rotated Gaussian latitude/longitude)
    (PR #244)

### Enhancements

- The peak memory usage during grid point coordinate computations has been reduced.
  This improvement applies only when grid computation using PROJ is enabled and the grid definition template used is either 3.20 (polar stereographic) or 3.30 (Lambert conformal).
  (#242 (thanks @amoutiers), PR #243 (thanks @amoutiers))

### Versions

```
grib 0.18.5
grib-cli 0.18.5
```

## [0.18.4] - 2026-09-08
### Enhancements

- API documentation and basic trait implementations has been added for structs in the projection module.
  (PR #240)
- The accuracy of latitudes/longitudes computed for the Mercator grids has been improved.
  (PR #241)

### Versions

```
grib 0.18.4
grib-cli 0.18.4
```

## [0.18.3] - 2026-09-06
### New supports

- Computation of grid point latitudes and longitudes:
  - Template 3.10 (Mercator)
    (Both a built-in implementation in pure Rust and an implementation using OSGeo PROJ (available through the `gridpoints-proj` feature) have been newly added.)
    (PR #238)
  - Template 3.30 (Lambert conformal)
    (A built-in implementation in pure Rust has been newly added. The implementation using OSGeo PROJ remains available through the `gridpoints-proj` feature.)
    (PR #236)

### Enhancements

- An API for implementing coordinate transformations based on projection methods in pure Rust has been added as the `projection` module.
  Currently, only the Mercator and Lambert conformal conic projections are available.
  (PR #219, PR #235)
- Decoding performance for data encoded using simple packing has improved by about 12.5%.
  (#220 (thanks @amoutiers), PR #221 (thanks @amoutiers))

### Enhancements to the CLI application `gribber`

- The CLI now uses less memory and performs less unnecessary work when decoding:
  - Latitude/longitude coordinates are no longer computed for binary exports.
    (#224 (thanks @amoutiers), PR #225 (thanks @amoutiers))
  - Decoded values in text exports are streamed without being collected first.
    (#233 (thanks @amoutiers), PR #234 (thanks @amoutiers))
- CLI input and output buffering has been improved:
  - Regular input files are read through a buffered reader instead of being loaded entirely into memory.
    (#229 (thanks @amoutiers), PR #232 (thanks @amoutiers))
  - Standard output is buffered for binary exports.
    (#227 (thanks @amoutiers), PR #231 (thanks @amoutiers))

### Versions

```
grib 0.18.3
grib-cli 0.18.3
```

## [0.18.2] - 2026-08-29
### New supports

- Reading, accessing, dumping, and writing section/template parameters:
  - Templates 5.50002 (defined by Météo-France)
    (#140, PR #218)

### Fixes

- Fixed support for templates 3.2, 3.3, 3.10, 3.41, 3.42, and 3.43.
  Although template structs were defined, they were not linked to `Section3Payload`.
  (PR #217)

### Versions

```
grib 0.18.2
grib-cli 0.18.2
```

## [0.18.1] - 2026-08-25
### Enhancements

- Trait implementations are added to improve the usability:
  - `Clone` for structs and enums under `def::grib2`
  - public traits (e.g. `encoder::WriteGrib2Ident`) for references
  (PR #216)

### Versions

```
grib 0.18.1
grib-cli 0.18.1
grib-template-derive 0.2.1
grib-template-helpers 0.2.1
```

## [0.18.0] - 2026-08-22
### New supports

- Reading, accessing, dumping, and writing section/template parameters:
  - Templates 3.2, 3.3, 3.10, 3.41, 3.42, 3.43
    (#140, PR #213)
  - Template 4.0, 4.1, 4.2, 4.5, 4.6
    (#140, PR #207, PR #208, PR #210)

### Enhancements

- The `WriteToBuffer` trait is now implemented for `Section4Payload`.
  (PR #207)
- The `MissingValue` trait has been added to check whether integer parameter values in templates are missing values.
  (PR #214)

### Breaking changes

- Due to changes in how field descriptions are handled, the signature of `Dump::dump` has changed.
  (PR #206, PR #210)
- `def::grib2::RefTime` has now renamed to `def::grib2::template::param_set::DateTime`, which is also intended to be used to represent other data components that denote dates and times.
  (PR #208)
- The 7 fields of `def::grib3::template::param_set::EarthShape` have been reorganized into 4 through nesting.
  (PR #208)
- The `rotated` field in `def::grib2::Template3_1` has been renamed to `lat_lon`.
  (PR #213)
- `FixedSurface::scale_factor_is_nan` and `FixedSurface::value_is_nan` have been removed because their functionality has been replaced by the more general-purpose `MissingValue` trait.
  Please rewrite your code to use `MissingValue::is_missing`.
  (PR #214)

### Enhancements to helper crates

- The `Dump` trait provided by grib-template-helpers now allows parent struct fields to override the descriptions of each template parameters (child struct fields) to be displayed for nested structs.
  This makes it easier to reuse structs.
  (PR #206, PR #210)

### Versions

```
grib 0.18.0
grib-cli 0.18.0
grib-template-derive 0.2.0
grib-template-helpers 0.2.0
```

## [0.17.1] - 2026-08-11
### Fixes

- Fixed a panic in encoding large finite ranges using simple packing.
  (#189 (thanks @amoutiers), PR #190 (thanks @amoutiers))
- Corrected the decoding of unsigned integers that were ultimately packed using complex packing. There was a potential issue where the decoded result would be an incorrect value when those integers were quite large.
  (PR #204)

### Versions

```
grib 0.17.1
grib-cli 0.17.1
```

## [0.17.0] - 2026-08-02
### Enhancements

- Public traits defined in `grib-template-helpers` crate are now re-exported in the library crate.
  It was not ideal for users to have to be aware of the `grib-template-helpers` helper crate.
  (PR #198)
- The encoder API (formerly the data encoding API) has been significantly enhanced:
  - A high-level API has been added. Previously, it was impossible to output GRIB2 messages without understanding the section structure within a message, but using the new high-level API makes it somewhat easier to output GRIB2 messages.
    (PR #199, PR #200, PR #201, PR #202)
  - Since the API has grown large enough to require separation from the main API namespace, it has been spun off into a separate "encoder" module.
    (PR #201)
  - Documentation has also been added.
  (PR #201)

### Breaking changes

- All public functions in the encoder API have been replaced with traits in the low-level API and structs in the high-level API.
  (PR #199)

### Others

- Decoding logic tests are relocated from the CLI crate to the library crate.
  (PR #197)

### Versions

```
grib 0.17.0
grib-cli 0.17.0
```

## [0.16.0] - 2026-07-18
### Enhancements

- Pure-Rust backends for following decoding supports are now available:
  - Template 5.40/7.40 (JPEG 2000 code stream format)
    (#191 (thanks @amoutiers), PR #192 (thanks @amoutiers))
  - Template 5.42/7.42 (CCSDS recommended lossless compression)
    (#185 (thanks @amoutiers), PR #186 (thanks @amoutiers), #187 (thanks @amoutiers), PR #188 (thanks @amoutiers))
- `wasm-default` feature has been added to provide better defaults for WebAssembly builds.
    (PR #195)

### Breaking changes

- The `non_exhaustive` attribute has been added to most of public enums to make them extensible;
  it is now possible to add enum variants for new error kinds, newly supported templates, and new user options without breaking backward compatibility.
  (PR #193)

### Versions

```
grib 0.16.0
grib-cli 0.16.0
```

## [0.15.6] - 2026-04-27
### New supports

- Reading, accessing, and dumping section/template parameters:
  - Template 3.101
    (#140, #167, PR #184)

### Enhancements to helper crates

- `TryFromSlice`, `WriteToBuffer`, and `Dump` traits, which are provided by grib-template-helpers, are now implemented by `[u8; N]`.
  (PR #184)
- Conversion between unsigned integer values and non-standard-length byte sequences is now supported by derive macros `TryFromSlice`, `WriteToBuffer`, and `Dump`, which are provided by grib-template-derive.
  (PR #184)

### Versions

```
grib 0.15.6
grib-cli 0.15.6
grib-template-derive 0.1.6
grib-template-helpers 0.1.4
```

## [0.15.5] - 2026-04-24
### Enhancements

- `Grib2SubmessageDecoder` now runs a consistency check between the number of grid points and the bit-map before decoding.
  (PR #182)

### Fixes

- Fix an issue in v0.15.4 that the number of points becomes inconsistent in the generated data containing a bit-map.
  (PR #181)

### Versions

```
grib 0.15.5
grib-cli 0.15.5
```

## [0.15.4] - 2026-04-21
### Enhancements

- Data encoding API now supports generating a bit-map from NaN values.
  (PR #178)

### Fixes

- Fix a minor bug in the iterator length handling in the bit-map decoding.
  This bug caused NaN padding to be added at the end when the total number of grid points was not divisible by 8 and a bit-map was being used.
  (PR #179)

### Versions

```
grib 0.15.4
grib-cli 0.15.4
```

## [0.15.3] - 2026-04-17
### Enhancements

- As with the struct for Section 1 (`def::grib2::Section1Payload`), users can now configure parameters for the struct for Section 3 (`def::grib2::Section3Payload`) and export them as binary data that forms part of the GRIB2 data.
  (PR #177)

### Versions

```
grib 0.15.3
grib-cli 0.15.3
grib-template-derive 0.1.5
```

## [0.15.2] - 2026-04-16
### New supports

- Data encoding methods:
  - simple packing
    (PR #172)
  - complex packing
    (PR #174, PR #176)

### Enhancements

- Data encoding API is newly available.
  (PR #172, PR #173, PR #175)

### Versions

```
grib 0.15.2
grib-cli 0.15.2
grib-template-derive 0.1.4
grib-template-helpers 0.1.3
```

## [0.15.1] - 2026-04-13
### Fixes

- Correct wrong multipliers used for latitudes and longitudes.
  The behavior has now been corrected for following conditions:
  - rotated latitude/longitude grids with `def::grib2::template::param_set::Rotation::rot_angle` being non-zero
  - latitude/longitude, rotated latitude/longitude, and Gaussian latitude/longitude grids with `def::grib2::template::param_set::Grid::initial_production_domain_basic_angle` being non-zero
   (#170 (thanks @CraigglesO), PR #171)

### Versions

```
grib 0.15.1
grib-cli 0.15.1
```

## [0.15.0] - 2026-04-01
### Breaking changes

- Type improvements:
  - The type of longitude parameters such as `def::grib2::template::param_set::Grid::first_point_lon` has been changed from a 32-bit signed integer to a 32-bit unsigned integer, in accordance with GRIB2 regulations.
    (PR #169)

### Versions

```
grib 0.15.0
grib-cli 0.15.0
```

## [0.14.0] - 2026-03-25
### New supports

- Rotated latitude/longitude grids (Template 3.1)
  (#154 (thanks @g1mv), PR #157)
- Reading, accessing, and dumping section/template parameters:
  - Templates 3.0, 3.1, 3.20, 3.30, 3.40
    (#140, PR #162, PR #163)

### Enhancements

- `GridShortName`, `GridPointIndex`, and `LatLons` traits are newly introduced for grid-related functionalities.
  (PR #165)

### Breaking changes

- Type improvements:
  - `UtcDateTime` has now been replaced by its equivalent type `def::grib2::RefTime`.
    (PR #159)
  - `SubMessage::dump` now returns `std::io::Error` instead of `GribError` since this method has been returning only standard IO errors since v0.13.3.
    (PR #159)
  - Types for grid definition parameters are replaced by ones under `def::grib2`. For example, `EarthShapeDefinitions` is replaced by `def::grib2::template::param_set::EarthShape`.
    (PR #162)
  - Methods `short_name`, `grid_shape`, `ij`, and `latlons` defined for each grids has been replaced by trait methods `GridShortName::short_name`, `GridPointIndex::grid_shape`, `GridPointIndex::ij`, and `LatLons::latlons`, respectively.
    (PR #165)
  - `SubMessage::latlons` has been replaced by a trait method `LatLons::latlons`.
    (PR #165)
  - `GridPointIterator`, a simple enum that merely wrapped multiple iterator instances into one, has been replaced by enum `GridPointLatLons`.
    (PR #166)
- Experimental feature `jpeg2000-unpack-with-openjpeg-experimental` has now been removed. That implementation is now available in `jpeg2000-unpack-with-openjpeg`.
  (#93 (thanks @sawyerzhu), PR #159)
- Latitude values returned from `latlons` methods, which are redefined as a trait method `LatLons::latlons` as mentioned above, are now normalized to the range `[-180°, 180°]`. If you want to use unnormalized values, please use `LatLons::latlons_unchecked` instead.
  (#106 (thanks @coredoesdev), #114 (thanks @ejd), PR #168)

### Enhancements to helper crates

- grib-template-derive now supports tuple structs, which are used for implementation of GRIB2 flags in the main crate.
  (PR #161)

### Versions

```
grib 0.14.0
grib-cli 0.14.0
grib-template-derive 0.1.3
grib-template-helpers 0.1.2
```

## [0.13.7] - 2026-02-26
### Enhancements

- `num_bits` warning flood during parallel file decode with the PNG format decoder is now avoided.
  (PR #158 (thanks @andyfangdz))
- Decoding of data encoded in the PNG format with a non-zero `num_bits` value is now regarded as tested.
  (PR #158 (thanks @andyfangdz), PR #160)

### Versions

```
grib 0.13.7
grib-cli 0.13.7
```

## [0.13.6] - 2026-02-18
### Fixes

-  Fix an issue where the decoded iterator length of simple packing could be slightly longer.
   This issue could occur when `(num_bits * num_encoded_points / 8).floor()` was equal to `(num_bits * (num_encoded_points + 1) / 8).floor()`.
   (PR #156)

### Fixes to helper crates

-  Fix an `ambiguous_derive_helpers` warning from nightly compiler, which will be a hard error in a futuer compiler release.
   (PR #155)

### Versions

```
grib 0.13.6
grib-cli 0.13.6
grib-template-derive 0.1.2
```

## [0.13.5] - 2025-10-31
### Fixes

-  Fix an error in the decoding logic for CCSDS recommended lossless compression.
   This issue concerned the calculation of the number of octets and occurred when the parameter `num_bits` was a multiple of 8.
   (#150 (thanks @KMarshland), PR #151)

### Versions

```
grib 0.13.5
grib-cli 0.13.5
```

## [0.13.4] - 2025-10-19
### New supports

- Reading, accessing, and dumping section/template parameters:
  - Sections 3, 4, 6
    (#140, PR #149)

### Enhancements

- Following new methods are now available:
  - `SubMessage::section3()`, `SubMessage::section4()` and `SubMessage::section6()` to access the parameters in Sections 3, 4, and 6 of the submessage respectively
    (#140, PR #149)

### Versions

```
grib 0.13.4
grib-cli 0.13.4
```

## [0.13.3] - 2025-10-16
### Fixes

- `SubMessage::dump()` now properly dumps sections that were read correctly and displays errors for sections that were not.
  Previously, if even 1 section failed to read, the entire dump would fail.
  (PR #147)

### Enhancements for CLI application `gribber`

- The "dump" subcommand now colors dump output by default.
  Using the `--no-color` option suppresses color output.
  (PR #146, PR #148)

### Versions

```
grib 0.13.3
grib-cli 0.13.3
```

## [0.13.2] - 2025-10-13
### New supports

- Reading, accessing, and dumping section/template parameters:
  - Section 1
    (#140, PR #145)
  - Templates 1.0, 1.1, 1.2
    (#140, PR #145)

### Enhancements

- Following new methods are now available:
  - `SubMessage::section1()` to access the parameters in Section 1 (and its template) of the submessage
    (#140, PR #145)

### Documentation improvements

- Documentation of parameter definition modules introduced at v0.13.1.
- Version information is now included in the CHANGELOG.md for all crates within the workspace.

### Versions

```
grib 0.13.2
grib-cli 0.13.2
grib-template-derive 0.1.1
grib-template-helpers 0.1.1
```

## [0.13.1] - 2025-10-07
### New supports

- Reading, accessing, and dumping section/template parameters:
  - Section 5
    (#140, PR #142, PR #144)
  - Templates 5.0, 5.1, 5.2, 5.3, 5.4, 5.40, 5.41, 5.42, 5.50, 5.51, 5.53, 5.61, 5.200
    (#140, PR #142, PR #144)

### Enhancements

- Following new methods are now available:
  - `SubMessage::section5()` to access the parameters in Section 5 (and its template) of the submessage
    (#140, PR #141, PR #142)
  - `SubMessage::dump()` to dump the parameters in Section 5 (and its template) of the submessage
    (#140, PR #141, PR #142)
  - `Grib2SubmessageDecoder::section5()` to access the parameters in Section 5 (and its template) of the submessage
    (#140, PR #141, PR #142)

### Enhancements for CLI application `gribber`

- New subcommand "dump" to dump the content of a GRIB submessage is now available.
  (#140, PR #143)

### Versions

```
grib 0.13.1
grib-cli 0.13.1
grib-template-derive 0.1.0
grib-template-helpers 0.1.0
```

## [0.13.0] - 2025-09-26
### Enhancements

- The separation of optional dependencies into crate features is now complete.
  Please enable or disable features as needed.
  - Decoding implementations requiring other crates have been split into separate crate features,
    allowing users who don't need them to disable them at build time.
    (#132, #134, #135)
  - As the number of crate features has increased, the `default` feature has been configured.
    (#137)
- Decoding performance improved for JPEG 2000 code stream format data.
  This improvement is currently available only when an experimental feature called `jpeg2000-unpack-with-openjpeg-experimental` is enabled.
  (#93, #136)

### Others

- Updated to the Rust 2024 Edition.
  (#139)

### Versions

```
grib 0.13.0
grib-build 0.4.4
grib-cli 0.13.0
```

## [0.12.1] - 2025-09-21
### Documentation improvements

- Crate-level documentation.
  (#138)

### Versions

```
grib 0.12.1
grib-cli 0.12.1
```

## [0.12.0] - 2025-09-08
### Enhancements

- `Grib2SubmessageDecoder::new()` is now available for decoding from byte sequences.
  (#129, #131)

### Breaking changes

- Error types for the decoder is much simplified.
  (#130)

### Others

- Updated dependencies on `png` and `proj` crates.

### Versions

```
grib 0.12.0
grib-cli 0.12.0
```

## [0.11.2] - 2025-08-05
### New supports

- Templates
  - Template 5.42/7.42 (CCSDS recommended lossless compression)
    (#94; #125)

### Others

- Fixed API documentation build failure on docs.rs
  (#124)

### Versions

```
grib 0.11.2
grib-cli 0.11.2
```

## [0.11.1] - 2025-07-14
### Documentation improvements

- Descriptions on features are now included in Cargo.toml and linked from README.md.
  (#121)
- API documentation on docs.rs and GitHub Pages now includes descriptions on feature-specific APIs.
  (#122)

### Fixes

- Correct the dependency on chrono to fix a build failure
  (#123)

### Versions

```
grib 0.11.1
grib-cli 0.11.1
```

## [0.11.0] - 2025-07-12
### New supports

- Code Tables
  - Code Table 1.2 (significance of reference time)
    (#119)

### Enhancements

- Now `IntoIter` trait is implemented for `&Grib2`.
  (#107)
- `Grib2` struct can now be created from an owned sequence of bytes as well using `from_bytes()`,
  which replaces `from_slice()` that only takes a borrowed sequence.
  (#117)
- 3 enhancements have been made to the time-related information APIs.
  (#119)
  - Introduction of the "time-calculation" feature and reduction of dependency on chrono crate.
    This crate no longer depends on chrono unless the "time-calculation" feature is explicitly enabled.
    This reduces the number of dependencies needed to build the code in cases where time calculations are not required.
  - Accessors to time-related information of a submessage.
    `SubMessage::temporal_raw_info()` and `SubMessage::temporal_info()`,
    which return reference time, forecast time, etc. in batches, are now available.
    The latter is available only when the "time-calculation" feature is enabled.
  - New feature to calculate forecast time.
    The new method `SubMessage::temporal_info()` mentioned above can be used to get the calculated forecast time.
    This forecast time is calculated from the reference time, the time elapsed from it and its units.
- An accessor, `SubMessage::identification()`, is newly introduced to return `Identification`.
  (#110 (thanks @ejd); #120)

### Enhancements for CLI application `gribber`

- CLI now uses `std::sync::LazyLock` and requires Rust 1.80 or higher for builds.
  Instead, it no longer depends on `once_cell` crate.
- Now that CLI can handle standard input/output, data can be exchanged with external commands through pipes.
  (#118)

### Others

- Suppressed warnings about untested JPEG 2000 code stream format decoding since it has passed plenty of operational testing.
  (#111 (thanks @agasparovic); #113 (thanks @jodavaho))
- As usual, followed the latest lint warnings.
  (e.g. #115 (thanks @ejd))
- As usual, updated dependencies.
  (e.g. #116 (thanks @ejd))

### Versions

```
grib 0.11.0
grib-cli 0.11.0
```

## [0.10.2] - 2024-10-02
### Fixed

- Library `grib`
  - Fixed longitude computation failures in the regular lat/lon and Gaussian grids when start/end latitudes are inconsistent with scanning mode. (#51, #103, #104)

### Versions

```
grib 0.10.2
grib-cli 0.10.2
```

## [0.10.1] - 2024-08-12
### Changed

- Library `grib`
  - Complex packing decoder now strictly checks that original field values are floating-points. (#95)

### Fixed

- Library `grib`
  - Fixed a possible issue that decoders returned wrong values when nbit is 0 and D is not 0, although no such data have been found so far. (#96)

### Versions

```
grib 0.10.1
grib-cli 0.10.1
```

## [0.10.0] - 2024-07-04
### Added

- Library `grib`
  - Support for regular Gaussian grids (Template 3.40). (#85, #90)
  - New method `SubMessage::grid_shape()` to access the grid shape without iteration. (#80)
  - New method `FixedSurface::unit()` to access the unit string defined for the type of the surface, if any. (#81)
  - New method `GridDefinitionTemplateValues::short_name()` to return the short name defined for the grid, based on ecCodes `gridType` strings. (#87)
  - New utility function `grib::utils::compute_gaussian_latitudes()` to compute Gaussian latitudes. (#92)
- Others
  - GRIB2 viewer web app for demo using the crate is now available. (#79, #83, #84)
  - Now that example code in README.md has been subject to testing, we can know any update omissions. (#89)

### Changed

- Library `grib`
  - `SubMessage::latlons()` now strictly returns an error for quasi-regular latitude/longitude grids as unsupported. (#86)
  - `LatLonGridIterator` has been renamed to `RegularGridIterator`. (#88)

### Contributors

- Thanks for sharing the data that cannot be processed.
  - @BruAPAHE (#85)

### Versions

```
grib 0.10.0
grib-cli 0.10.0
```

## [0.9.2] - 2024-05-24
### Added

- Library `grib`
  - Support for first-order spatial differencing in the complex packing decoder. (#78)
  - Support for Code Table 5.6 (order of spatial differencing). (#78)

### Contributors

- Thanks for sharing the data that cannot be processed.
  - @animus27 (#77)

### Versions

```
grib 0.9.2
grib-cli 0.9.2
```

## [0.9.1] - 2024-04-03
### Fixed

- Library `grib`
  - Fix `FixedValueIterator` crash after iteration completion. (#75, #76)

### Contributors

- Thanks for reporting a bug and providing its fix.
  - @shastro (#75, #76)

### Versions

```
grib 0.9.1
grib-build 0.4.3
grib-cli 0.9.1
```

## [0.9.0] - 2024-02-04

### Added

- Library `grib`
  - New feature `gridpoints-proj` to compute coordinates of grid points using `proj` crate. (#69)
  - Support for Code Table 3.2 (shape of the reference system). (#70)
  - Support for Code Table 3.5 (projection centre). (#73)
  - Support for Template 3.20 (polar stereographic). (#73)
    - Feature `gridpoints-proj` needs to be enabled to use this support.
  - Support for Template 3.30 (Lambert conformal). (#69, #71, #72)
    - Feature `gridpoints-proj` needs to be enabled to use this support.
  - Grid point index iterator API to allow users to use grid point indices. (#67)
  - Support for building WASM. (#65)

### Changed

- Library `grib`
  - Improved the module structure to make the source code a little more readable and easier to contribute. (#66)
- Others
  - Improved descriptions on template support in README. (#74)

### Versions

```
grib 0.9.0
grib-cli 0.9.0
```

## [0.8.0] - 2023-11-11
### Added

- Library `grib`
  - Support for GRIB files with non-GRIB byte sequences between messages. (#60)
  - Support for Code Table 5.5 (missing value management for complex packing). (#61)
  - Support for Template 5.2/7.2 (PNG format). (#62)
  - New example scripts:
    - examples/check_decoding_of_files.rs
- Others
  - The project has begun using GitHub Discussions as a forum. (#58)

### Changed

- Library `grib`
  - Due to support for the input with non-GRIB byte sequences between messages, the reader now behaves differently (#60):
    - If non-GRIB byte sequences are included in the input, the reader used to return an error, but now it skips those sequences and try to find the next GRIB message in the input.
    - If there is no GRIB data in the input byte sequence, the reader used to return an error, but now it successfully reads empty data.
  - Non-API changes:
    - Users are now suggested to run `git submodule update --init` in build failure. (#57)

### Fixed

- Library `grib`
  - Fixed an issue that the decoder returned wrong values when nbit is 0 in Template 5.3/7.3 (complex packing and spatial differencing). (#63)

### Contributors

- Thanks for letting us know about the need for the forum.
  - Tom Clark
- Thanks for sharing the data that cannot be processed.
  - @sapiennervosa (#59)

### Versions

```
grib 0.8.0
grib-cli 0.8.0
```

## [0.7.1] - 2023-04-20
### Added

- Library `grib`
  - Support for Template 5.41/7.41 (PNG format). (#53, #55)
- Others
  - GRIB tools from ecCodes are now mentioned in a section on comparison of GRIB processors in the cookbook. (#52)

### Fixed

- Library `grib`
  - Fixed an issue that `size_hint()` results do not change after consuming iterator items. (#50, #54)

### Versions

```
grib 0.7.1
grib-cli 0.7.1
```

## [0.7.0] - 2023-02-09
### Added

- Library `grib`
  - Support for computation of latitudes and longitudes of grid points (for the lat/lon grid (Template 3.0)). (#39, #41, #43)

### Changed

- Library `grib`
  - Now most module hierarchies in the crate have been removed from API and all types except code tables are available directly under the crate root.
    This makes it easier to import types and get a full picture of the types in the crate via API references.
    Note that type names are not changed in this release. (#44, #47)
  - Non-API changes:
    - Cleaned up superfluous use statements. (#45)
- CLI application `gribber` built on the top of the Rust library
  - The "decode" subcommand now prints grid points' lat/lon values as well as data. (#40)
- Others
  - Now README.md includes example code to show the usage of the API. (#48)
  - The word "surface" used in README.md and elsewhere to describe a submessage is now replaced with "layers". (#49)

### Fixed

- Library `grib`
  - Fixed an issue that wrong offset values are stored in reading a message starting from a non-zero position, which may result in incorrect value output, panics, etc. (#38, #42)
  - Fixed an issue that wrong Section 0 and 1 information is linked with submessages returned from iterators for multi-message data. (#37, #46)

### Contributors

- Thanks for reporting issues fixed in this release:
  - @LafeWessel (#37, #38)

### Versions

```
grib 0.7.0
grib-build 0.4.2
grib-cli 0.7.0
```

## [0.6.1] - 2023-01-29
### Added

- Library `grib`
  - Support for zero width groups in Template 5.3/7.3 decoder. (#31)
  - Support for the number of spatial differencing extra descriptors other than 2 in Template 5.3/7.3 decoder. (#33, #36)
  - Support for cases where nbit is 0 in following decoders (#35):
    - Template 5.3/7.3 (complex packing and spatial differencing)
    - Template 5.40/7.40 (JPEG 2000 code stream format)
- CLI application `gribber` built on the top of the Rust library
  - New subcommand "completions" to generate shell completions.

### Changed

- Library `grib`
  - Verify that encoding parameter values are supported before decoding the data encoded with complex packing.
- CLI application `gribber` built on the top of the Rust library
  - The version of `clap` used is now 4.1 (no change in behavior except for messages).

### Fixed

- Library `grib`
  - Fixed a panic with an assertion failure (with a message "assertion failed" in Template 5.3/7.3 decoder. (#29, #31)
    - Correctly use spatial differencing extra descriptors in Template 7.3.
    - Correct offset bit calculation in handling non-zero width groups.
  - Fixed a panic with an index out-of-bounds error (with a message "range end index 4 out of range for slice of length 3") in Template 5.3/7.3 decoder. (#32, #35)

### Contributors

- Thanks for reporting issues concerning this release:
  - @LafeWessel (#29, #32)

### Versions

```
grib 0.6.1
grib-build 0.4.1
grib-cli 0.6.1
```

## [0.6.0] - 2022-11-13
### Added

- Library `grib`
  - Multi-message data support in `Grib2` using newly introduced iterator-based parsers internally.
  - New method `Grib2::len()` for submessage list length checking.
  - New `Grib2SubmessageDecoder`, which returns an iterator of decoded values in a submessage. (#27)
  - New experimental parser API `Grib2SubmessageStream`, which parses GRIB2 data as an iterator.
    Currently this is experimental and users cannot use decoders with this API.
- CLI application `gribber` built on the top of the Rust library
  - Multi-message data support. (#21)

### Changed

- Library `grib`
  - `Grib2` is now re-exported at the crate root.
  - Unnecessarily strong trait boundaries for `Grib2::iter()`, `Grib2::submessages()`, and `Grib2::sections()` are removed.
  - `Grib2::sections()` now return an iterator instead of a slice.
  - `Identification::ref_time()` now returns `Result` instead of directly returning `chrono::DateTime`.
    So, this method will not panic even if the reference time in the GRIB file is invalid. (#28)
  - `SubMessageIterator` is renamed as `SubmessageIterator`.
  - Non-API changes
    - Development version of the library's API documentation is now available on GitHub Pages. (#22)
- CLI application `gribber` built on the top of the Rust library
  - The application now uses `anyhow` for error handling instead of a custom error type in order to reduce boilerplate code.
  - The version of `clap` used is now 4.0. (#26)
  - User-invisible changes
    - Duplication in test code for CLI has been eliminated so that commonalities and differences between test cases get clarified.
    - Test code for CLI has been reorganized for better accessibility.
- Others
  - Source code for CLI has been separated from the "grib" library package as "grib-cli" for the separation of dependencies. (#23)
  - Cookbook has been migrated from mdBook to rustdoc so that the code in the documentation is now always tested against the library's API. (#25)
  - `aarch64-apple-darwin` is added to the target architecture list in nightly building.
  - Enabled link time optimization and symbol stripping in release builds to improve runtime performance and reduce the size of builds.

### Removed

- Library `grib`
  - `Grib2::scan()` has been removed in favor of newly introduced iterator-based parsers.
  - `Grib2::info()` has been removed since it does not make sense for multi-message data.
  - `Grib2::get_values()` has been removed in favor of newly introduced `Grib2SubmessageDecoder`. (#24)
  - An enum variant `GribError::ValidationError` has been removed since its functionality is now included in `GribError::ParseError`.

### Fixed

- CLI application `gribber` built on the top of the Rust library
  - Fixed an issue that "Something unexpected happend" is shown when a wrong message index is given to the "decode" subcommand

### Versions

```
grib 0.6.0
grib-build 0.4.0
grib-cli 0.6.0
```

## [0.5.0] - 2022-07-10
### Added

- Library `grib`
  - Support for Section 6 (Bit-map Section). (#19)

### Changed

- Library `grib`
  - There is a small change in arguments of `decoders::dispatch()`.
- CLI application `gribber` built on the top of the Rust library
  - The "list" subcommand now displays the number of grid points and ones whose values are NaN. (#20)
  - The version of `clap` used is now 3.2 (no change in behavior).

### Contributors

- Thanks for sending PRs to this release:
  - @resistor (#18)

### Versions

```
grib 0.5.0
```

## [0.4.3] - 2022-01-15

### Changed

- CLI application `gribber` built on the top of the Rust library
  - The performance of the "decode" subcommand is improved for big-endian binary output.

### Versions

```
grib 0.4.3
```

## [0.4.2] - 2022-01-13

### Changed

- CLI application `gribber` built on the top of the Rust library
  - The performance of the "decode" subcommand is improved.
  - The version of `clap` used is now 3 (no change in behavior except for messages).

### Versions

```
grib 0.4.2
```

## [0.4.1] - 2022-01-03
### Added

- Library `grib`
  - Simple and easy-to-use reading APIs `from_reader())` and `from_slice()`.

### Versions

```
grib 0.4.1
```

## [0.4.0] - 2021-12-29
### Added

- Library `grib`
  - New method `Grib2::iter()` for iteration over submessages.
  - Support for GRIB2 Code Table 4.5.
  - Support for Template 5.40/7.40 (JPEG 2000 code stream format).
  - Support for cases where nbit is 0 in the Template 5.0/7.0 (simple packing) decoder.
- Others
  - Documentation on comparison of GRIB2 data operations among tools.

### Changed

- Library `grib`
  - Reorganize APIs of code tables, data types and decoders.
  - `datatypes::ForecastTime` structs are now used for the data representation of forecast time
    instead of tuples.
- Others
  - Update to the Rust 2021 Edition

### Contributors

- Thanks for sending PRs to this release:
  - @Quba1
  - @crepererum
  - @mulimoen

### Versions

```
grib 0.4.0
grib-build 0.3.0
```

## [0.3.0] - 2021-05-04
### Added

- Library `grib`
  - New interfaces of surfaces (submessages).
  - New interfaces of code tables.
  - Support for GRIB2 Code Tables 0.0, 3.1, 4.0 to 4.4, and 5.0.
  - New example scripts (#1):
    - examples/decode_surface.rs
    - examples/list_surfaces.rs

### Changed

- Library `grib`
  - All previous interfaces of code tables are now replaced by above-mentioned new ones.
    Old ones were just constant arrays and their features were limited.
  - Old submessage API is now replaced by above-mentioned new one.
    Old one only returned indices of relevant sections and was not useful.
  - Replace hard-coded GRIB2 Code Tables 1.1 to 1.4 with the latest ones from WMO's repository.

- CLI application `gribber` built on the top of the Rust library
  - "inspect" now shows sections and templates used in each surface (submessage).
  - "list" now shows attributes of each surface, such as an element name and forecast time.

### Versions

```
grib 0.3.0
grib-build 0.2.0
```

## [0.2.0] - 2021-01-24
### Added

- Library `grib`
  - Support for Common Code Table C-11.
  - Support for Template 5.3/7.3 (complex packing and spatial differencing).
  - Support for non-16-bits values in the Template 5.0/7.0 (simple packing) decoder
  - Support for non-8-bits values in the Template 5.200/7.200 (run-length encoding) decoder

### Changed

- Library `grib`
  - Replace Code Table 1.0 with Common Code Table C-0.

- CLI application `gribber` built on the top of the Rust library
  - Try to colorize even when using a pager.

### Versions

```
grib 0.2.0
grib-build 0.1.0
```

## [0.1.0] - 2020-06-07
### Added

- Initial release
- Library `grib`
  - Ability to read and check the basic structure of GRIB2
  - Decoding feature supporting Templates 5.0/7.0 (simple packing) and
    5.200/7.200 (run-length encoding)
- CLI application `gribber` built on the top of the Rust library
  - 4 subcommands:
    - decode: data export as text and flat binary files
    - info: display of identification information
    - inspect: display of information mainly for development purpose such as template numbers
    - list: display of a list of sections (the style is still tentative)

### Versions

```
grib 0.1.0
```

[unreleased]: https://github.com/noritada/grib-rs/compare/v0.21.2...HEAD
[0.21.2]: https://github.com/noritada/grib-rs/compare/v0.21.1...v0.21.2
[0.21.1]: https://github.com/noritada/grib-rs/compare/v0.21.0...v0.21.1
[0.21.0]: https://github.com/noritada/grib-rs/compare/v0.20.4...v0.21.0
[0.20.4]: https://github.com/noritada/grib-rs/compare/v0.20.3...v0.20.4
[0.20.3]: https://github.com/noritada/grib-rs/compare/v0.20.2...v0.20.3
[0.20.2]: https://github.com/noritada/grib-rs/compare/v0.20.1...v0.20.2
[0.20.1]: https://github.com/noritada/grib-rs/compare/v0.20.0...v0.20.1
[0.20.0]: https://github.com/noritada/grib-rs/compare/v0.19.1...v0.20.0
[0.19.1]: https://github.com/noritada/grib-rs/compare/v0.19.0...v0.19.1
[0.19.0]: https://github.com/noritada/grib-rs/compare/v0.18.6...v0.19.0
[0.18.6]: https://github.com/noritada/grib-rs/compare/v0.18.5...v0.18.6
[0.18.5]: https://github.com/noritada/grib-rs/compare/v0.18.4...v0.18.5
[0.18.4]: https://github.com/noritada/grib-rs/compare/v0.18.3...v0.18.4
[0.18.3]: https://github.com/noritada/grib-rs/compare/v0.18.2...v0.18.3
[0.18.2]: https://github.com/noritada/grib-rs/compare/v0.18.1...v0.18.2
[0.18.1]: https://github.com/noritada/grib-rs/compare/v0.18.0...v0.18.1
[0.18.0]: https://github.com/noritada/grib-rs/compare/v0.17.1...v0.18.0
[0.17.1]: https://github.com/noritada/grib-rs/compare/v0.17.0...v0.17.1
[0.17.0]: https://github.com/noritada/grib-rs/compare/v0.16.0...v0.17.0
[0.16.0]: https://github.com/noritada/grib-rs/compare/v0.15.6...v0.16.0
[0.15.6]: https://github.com/noritada/grib-rs/compare/v0.15.5...v0.15.6
[0.15.5]: https://github.com/noritada/grib-rs/compare/v0.15.4...v0.15.5
[0.15.4]: https://github.com/noritada/grib-rs/compare/v0.15.3...v0.15.4
[0.15.3]: https://github.com/noritada/grib-rs/compare/v0.15.2...v0.15.3
[0.15.2]: https://github.com/noritada/grib-rs/compare/v0.15.1...v0.15.2
[0.15.1]: https://github.com/noritada/grib-rs/compare/v0.15.0...v0.15.1
[0.15.0]: https://github.com/noritada/grib-rs/compare/v0.14.0...v0.15.0
[0.14.0]: https://github.com/noritada/grib-rs/compare/v0.13.7...v0.14.0
[0.13.7]: https://github.com/noritada/grib-rs/compare/v0.13.6...v0.13.7
[0.13.6]: https://github.com/noritada/grib-rs/compare/v0.13.5...v0.13.6
[0.13.5]: https://github.com/noritada/grib-rs/compare/v0.13.4...v0.13.5
[0.13.4]: https://github.com/noritada/grib-rs/compare/v0.13.3...v0.13.4
[0.13.3]: https://github.com/noritada/grib-rs/compare/v0.13.2...v0.13.3
[0.13.2]: https://github.com/noritada/grib-rs/compare/v0.13.1...v0.13.2
[0.13.1]: https://github.com/noritada/grib-rs/compare/v0.13.0...v0.13.1
[0.13.0]: https://github.com/noritada/grib-rs/compare/v0.12.1...v0.13.0
[0.12.1]: https://github.com/noritada/grib-rs/compare/v0.12.0...v0.12.1
[0.12.0]: https://github.com/noritada/grib-rs/compare/v0.11.2...v0.12.0
[0.11.2]: https://github.com/noritada/grib-rs/compare/v0.11.1...v0.11.2
[0.11.1]: https://github.com/noritada/grib-rs/compare/v0.11.0...v0.11.1
[0.11.0]: https://github.com/noritada/grib-rs/compare/v0.10.2...v0.11.0
[0.10.2]: https://github.com/noritada/grib-rs/compare/v0.10.1...v0.10.2
[0.10.1]: https://github.com/noritada/grib-rs/compare/v0.10.0...v0.10.1
[0.10.0]: https://github.com/noritada/grib-rs/compare/v0.9.2...v0.10.0
[0.9.2]: https://github.com/noritada/grib-rs/compare/v0.9.1...v0.9.2
[0.9.1]: https://github.com/noritada/grib-rs/compare/v0.9.0...v0.9.1
[0.9.0]: https://github.com/noritada/grib-rs/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/noritada/grib-rs/compare/v0.7.1...v0.8.0
[0.7.1]: https://github.com/noritada/grib-rs/compare/v0.7.0...v0.7.1
[0.7.0]: https://github.com/noritada/grib-rs/compare/v0.6.1...v0.7.0
[0.6.1]: https://github.com/noritada/grib-rs/compare/v0.6.0...v0.6.1
[0.6.0]: https://github.com/noritada/grib-rs/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/noritada/grib-rs/compare/v0.4.3...v0.5.0
[0.4.3]: https://github.com/noritada/grib-rs/compare/v0.4.2...v0.4.3
[0.4.2]: https://github.com/noritada/grib-rs/compare/v0.4.1...v0.4.2
[0.4.1]: https://github.com/noritada/grib-rs/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/noritada/grib-rs/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/noritada/grib-rs/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/noritada/grib-rs/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/noritada/grib-rs/releases/tag/v0.1.0
