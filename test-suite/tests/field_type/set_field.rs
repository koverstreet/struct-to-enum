#![allow(dead_code)]

extern crate struct_to_enum;

use struct_to_enum::{FieldType, SetField};

#[derive(FieldType, Debug, Default, PartialEq)]
struct SetConfig {
    width: u32,
    height: u32,
    #[stem_type(skip)]
    name: String,
}

#[derive(FieldType, Debug, PartialEq)]
struct SetPair<A, B> {
    first: A,
    second: B,
}

#[test]
fn sets_the_variants_field() {
    let mut c = SetConfig::default();
    c.set_field(SetConfigFieldType::Height(1080));
    assert_eq!((c.width, c.height), (0, 1080));
    c.set_field(SetConfigFieldType::Width(1920));
    assert_eq!((c.width, c.height), (1920, 1080));
}

#[test]
fn round_trips_through_the_array() {
    let src = SetConfig {
        width: 1,
        height: 2,
        name: "src".into(),
    };
    let fields: [SetConfigFieldType; 2] = src.into();

    let mut dst = SetConfig::default();
    for f in fields {
        dst.set_field(f);
    }
    assert_eq!((dst.width, dst.height, dst.name.as_str()), (1, 2, ""));
}

#[test]
fn generic() {
    let mut p = SetPair {
        first: 1_i32,
        second: "a",
    };
    p.set_field(SetPairFieldType::Second("b"));
    assert_eq!(
        p,
        SetPair {
            first: 1,
            second: "b"
        }
    );
}

#[cfg(feature = "nested-type")]
mod nested {
    use struct_to_enum::{FieldType, SetField};

    #[derive(FieldType, Debug, Default, PartialEq)]
    struct SetColor {
        r: u8,
        g: u8,
        b: u8,
    }

    #[derive(FieldType, Debug, Default, PartialEq)]
    struct SetPixel {
        x: i32,
        #[stem_type(nested)]
        color: SetColor,
    }

    #[test]
    fn sets_a_nested_field() {
        let mut p = SetPixel::default();
        p.set_field(SetPixelFieldType::G(7));
        p.set_field(SetPixelFieldType::X(3));
        assert_eq!(
            p,
            SetPixel {
                x: 3,
                color: SetColor { r: 0, g: 7, b: 0 }
            }
        );
    }
}
