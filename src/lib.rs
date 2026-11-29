#![doc = include_str!(concat!(env!("OUT_DIR"), "/doc.txt"))]
#![cfg_attr(doc, deny(warnings))]
#![cfg_attr(docsrs, feature(doc_cfg, doc_notable_trait))]

pub mod codetables;
mod context;
pub mod cookbook;
mod datatypes;
mod decoder;
pub mod def;
pub mod encoder;
mod error;
mod grid;
mod helpers;
mod parser;
pub mod projection;
mod reader;
#[cfg(test)]
mod test_utils;
mod time;
pub mod utils;

pub use grib_template_helpers::{
    Dump, FieldOffset, FixedSize, MissingValue, ReadFixedField, TryFromSlice, WriteToBuffer,
};

pub use crate::{
    codetables::Code::{self, Name, Num},
    context::*,
    datatypes::*,
    decoder::*,
    error::*,
    grid::{
        GridDefinitionTemplateValues, GridPointIndex, GridPointIndexIterator, GridPointLatLons,
        GridShortName, LatLons,
    },
    parser::*,
    reader::*,
    time::*,
};

// temporarily works around the conflict between devel/v0.21 and devel/v0.22
#[rustfmt::skip]
pub use grib_template_helpers::CodeTable;

#[doc = include_str!("../README.md")]
#[cfg(doctest)]
pub struct ReadmeDoctests;
