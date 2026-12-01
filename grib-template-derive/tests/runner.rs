mod code_table;
mod code_table_cct;
mod dump_code_table;
mod dump_context;
mod dump_missing;
mod field_offset;

// temporarily works around the conflict between release/v0.21 and devel/v0.22
mod tuple_struct_u16;

#[test]
fn tests() {
    let t = trybuild::TestCases::new();
    t.pass("tests/dump.rs");
    t.pass("tests/dump_for_option.rs");
    t.pass("tests/dump_for_vec.rs");
    t.pass("tests/dump_with_doc_overrides.rs");
    t.pass("tests/try_from_slice.rs");
    t.pass("tests/try_from_slice_for_enum.rs");
    t.pass("tests/try_from_slice_for_option.rs");
    t.pass("tests/write_to_buffer.rs");
}
