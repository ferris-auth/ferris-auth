use super::*;

#[test]
fn nullable_session_marker_preserves_independent_capabilities() {
    let batches = vec!["nullable team dates".into()];
    let legacy = vec!["legacy".into()];
    let dates = schema_marker(&batches);
    let (mut versions, mut batches) =
        SchemaVersions::install_plan(batches, &legacy, Some("keys".into()));
    let keys = versions.fresh.clone();
    versions.append_unselected(&mut batches, "unselected".into());
    let capability = versions.capability(&versions.fresh).unwrap();
    assert!(capability.unselected && capability.manual_key_disable);
    let capability = versions.capability(&keys).unwrap();
    assert!(!capability.unselected && capability.manual_key_disable);
    let capability = versions.capability(&dates).unwrap();
    assert!(!capability.unselected && !capability.manual_key_disable);
    assert!(versions.capability("unknown").is_err());
}
