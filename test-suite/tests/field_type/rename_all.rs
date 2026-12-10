#![allow(dead_code)]
// the generated enums must allow their own non-PascalCase variants
#![deny(non_camel_case_types)]

extern crate struct_to_enum;

use struct_to_enum::FieldType;

#[derive(FieldType)]
#[stem_type_derive(Debug, PartialEq)]
#[stem_type_rename_all("snake_case")]
struct Snake {
    first_field: i32,
    second: bool,
}

#[derive(FieldType)]
#[stem_type_derive(Debug, PartialEq)]
#[stem_type_rename_all("SCREAMING_SNAKE_CASE")]
struct Screaming {
    first_field: i32,
}

#[derive(FieldType)]
#[stem_type_derive(Debug, PartialEq)]
#[ste_type_rename_all("camelCase")]
struct Camel {
    first_field: i32,
}

#[derive(FieldType)]
#[stem_type_derive(Debug, PartialEq)]
#[stem_type_rename_all("PascalCase")]
struct Pascal {
    first_field: i32,
}

#[derive(FieldType)]
#[stem_type_derive(Debug, PartialEq)]
#[stem_type_rename_all("snake_case")]
struct Raw {
    r#type: u8,
}

#[test]
fn snake_case() {
    let fields: [SnakeFieldType; 2] = Snake {
        first_field: 1,
        second: true,
    }
    .into();
    assert_eq!(
        fields,
        [SnakeFieldType::first_field(1), SnakeFieldType::second(true)]
    );
}

#[test]
fn screaming_snake_case() {
    let fields: [ScreamingFieldType; 1] = Screaming { first_field: 1 }.into();
    assert_eq!(fields, [ScreamingFieldType::FIRST_FIELD(1)]);
}

#[test]
fn camel_case() {
    let fields: [CamelFieldType; 1] = Camel { first_field: 1 }.into();
    assert_eq!(fields, [CamelFieldType::firstField(1)]);
}

#[test]
fn pascal_case_explicit() {
    let fields: [PascalFieldType; 1] = Pascal { first_field: 1 }.into();
    assert_eq!(fields, [PascalFieldType::FirstField(1)]);
}

#[test]
fn raw_identifier() {
    let fields: [RawFieldType; 1] = Raw { r#type: 7 }.into();
    assert_eq!(fields, [RawFieldType::r#type(7)]);
}
