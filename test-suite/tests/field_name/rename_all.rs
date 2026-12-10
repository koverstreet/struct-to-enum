#![allow(dead_code)]
// the generated enums must allow their own non-PascalCase variants
#![deny(non_camel_case_types)]

extern crate struct_to_enum;

use struct_to_enum::{FieldName, FieldNames};

#[derive(FieldName)]
#[stem_name_rename_all("snake_case")]
struct Snake {
    first_field: i32,
    second: bool,
}

#[derive(FieldName)]
#[ste_name_rename_all("SCREAMING_SNAKE_CASE")]
struct Screaming {
    first_field: i32,
}

#[test]
fn snake_case() {
    assert_eq!(
        Snake::field_names(),
        [SnakeFieldName::first_field, SnakeFieldName::second]
    );
}

#[test]
fn screaming_snake_case() {
    assert_eq!(Screaming::field_names(), [ScreamingFieldName::FIRST_FIELD]);
}
