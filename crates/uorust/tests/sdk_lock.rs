//! The standalone crate must bind the same SDK lock as the workspace.

#[test]
fn packaged_sdk_lock_matches_workspace_authority() {
    assert!(
        include_bytes!("../assets/prismpm.lock").as_slice()
            == include_bytes!("../../../prismpm.lock").as_slice(),
        "packaged SDK lock differs from canonical root prismpm.lock"
    );
}
