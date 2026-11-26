//! Independently parse every physical CSV kind, retaining literal colour lists and unknown values.
use super::*;
use ecad_adapters::encode_physical_connection_csv;

#[test]
fn physical_columns_roundtrip_literal_lists_and_exact_area_with_blank_unknown_draft_values() {
    let mut p = project();
    let wire = ConductorId::new(1).unwrap();
    let colours = vec!["green, \"pale\"".to_owned(), "yellow Ω".to_owned()];
    p.set_conductor_physical(
        wire,
        ConductorPhysical {
            core_mark: Some(CoreMark::new("001".into()).unwrap()),
            colours: Some(PhysicalColours::new(colours.clone()).unwrap()),
            nominal_area: Some(NominalArea::new(u64::MAX).unwrap()),
        },
    )
    .unwrap();
    p.insert_conductor(Conductor::new(ConductorId::new(800).unwrap(), None, None))
        .unwrap();
    let cable = p.cables().next().unwrap();
    let empty = Cable::new(
        CableId::new(800).unwrap(),
        "Empty",
        cable.endpoint(End::A),
        cable.endpoint(End::B),
        [],
    )
    .unwrap();
    p.insert_cable(empty).unwrap();
    let session = Session::new(p);
    let report = ConnectionReport::from_session(&session);
    for kind in kind_list() {
        let rows = parse_csv(&encode_physical_connection_csv(&report, kind));
        let conductor = column(&rows, "conductor_id");
        let mark = column(&rows, "core_mark");
        let colour = column(&rows, "physical_colours_json");
        let area = column(&rows, "nominal_area_mm2");
        let mut matched = 0;
        for row in &rows[1..] {
            if row[conductor] == wire.to_string() {
                matched += 1;
                assert_eq!(row[mark], "001");
                assert_eq!(
                    serde_json::from_str::<Vec<String>>(&row[colour]).unwrap(),
                    colours
                );
                assert_eq!(row[area], "18446744073709.551615");
            } else {
                assert!(row[mark].is_empty() && row[colour].is_empty() && row[area].is_empty());
            }
        }
        assert!(matched > 0);
    }
}
