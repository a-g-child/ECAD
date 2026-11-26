//! Exact physical input boundaries and atomic cable-local marking invariants.
use ecad_domain::*;

#[test]
fn nominal_area_parses_exactly_without_rounding_and_roundtrips_the_full_integer_range() {
    for (input, units, display) in [
        ("0.75", 750000, "0.75"),
        ("1.000000", 1000000, "1"),
        ("0.000001", 1, "0.000001"),
        ("0002.0500", 2050000, "2.05"),
        ("18446744073709.551615", u64::MAX, "18446744073709.551615"),
    ] {
        let area = NominalArea::parse_mm2(input).unwrap();
        assert_eq!(area.square_micrometres(), units);
        assert_eq!(area.format_mm2(), display);
        assert_eq!(NominalArea::parse_mm2(&area.format_mm2()).unwrap(), area);
    }
    for invalid in [
        "",
        "0",
        "0.000000",
        "-1",
        "+1",
        "1e3",
        "1,5",
        " 1",
        "1 ",
        "1.0000000",
        "18446744073709.551616",
        "18446744073710",
        ".75",
        "1.",
        "1.2.3",
        "١",
    ] {
        assert!(NominalArea::parse_mm2(invalid).is_err(), "{invalid}");
    }
    assert!(NominalArea::new(0).is_err());
}

#[test]
fn descriptions_preserve_literal_components_and_reject_invalid_or_duplicate_values() {
    let colours = PhysicalColours::new(vec!["green, pale".into(), "yellow Ω".into()]).unwrap();
    assert_eq!(colours.descriptions(), ["green, pale", "yellow Ω"]);
    for invalid in [
        vec![],
        vec![""],
        vec!["white", "white"],
        vec![" white"],
        vec!["red\nblue"],
        vec!["a", "b", "c", "d"],
    ] {
        assert!(PhysicalColours::new(invalid.into_iter().map(str::to_owned).collect()).is_err());
    }
    assert!(CoreMark::new("é".repeat(128)).is_ok());
    assert!(CoreMark::new("é".repeat(129)).is_err());
    assert_eq!(CoreMark::new("001".into()).unwrap().as_str(), "001");
    for invalid in ["", " ", "1\t", "\u{2003}1", "1\u{0}"] {
        assert!(CoreMark::new(invalid.into()).is_err());
    }
}
