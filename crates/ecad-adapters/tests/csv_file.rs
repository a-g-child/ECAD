//! Generated report output never truncates an invalid destination.
use ecad_adapters::write_connection_csv;
use std::fs;
#[test]
fn staged_csv_replaces_only_an_explicit_regular_output() {
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().join("quoted.CSV");
    fs::write(&output, b"old output").unwrap();
    let csv = "\"device\",\"terminal\"\n\"é, \"\"quoted\"\"\",\"2\"\n";
    write_connection_csv(&output, csv).unwrap();
    assert_eq!(fs::read_to_string(&output).unwrap(), csv);
    let project = dir.path().join("project.json");
    fs::write(&project, b"project bytes").unwrap();
    assert!(write_connection_csv(&project, csv).is_err());
    assert_eq!(fs::read(project).unwrap(), b"project bytes");
    assert!(write_connection_csv(&dir.path().join("missing/out.csv"), csv).is_err());
    assert!(write_connection_csv(dir.path(), csv).is_err());
}
#[cfg(unix)]
#[test]
fn symbolic_link_output_is_rejected_without_changing_its_target() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("original.csv");
    let link = dir.path().join("link.csv");
    fs::write(&target, b"preserve").unwrap();
    std::os::unix::fs::symlink(&target, &link).unwrap();
    assert!(write_connection_csv(&link, "replacement").is_err());
    assert_eq!(fs::read(target).unwrap(), b"preserve");
}
