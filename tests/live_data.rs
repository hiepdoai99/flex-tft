use flex_tft::{
    data::{
        current_dataset, is_older, parse_dataset, patch_key, preferred_dataset, validate_state,
    },
    engine::{rank_augments, rank_comps},
    model::GameState,
};

#[test]
fn live_set19_snapshot_has_consistent_real_references() {
    let d = current_dataset();
    assert_eq!(d.set, "Set 19");
    assert!(!d.demo);
    assert!(d.champions.len() >= 50);
    assert!(d.augments.len() >= 100);
    assert!(d.comps.len() >= 3);
    assert!(d.champions.iter().any(|c| c.cost == 7));
    assert!(d.augments.iter().any(|a| a.tier == "S"));
    let s = GameState::example(&d);
    validate_state(&s, &d).unwrap();
    assert_eq!(rank_comps(&s, &d).len(), d.comps.len());
}

#[test]
fn numeric_patch_order_does_not_confuse_19_10_with_19_2() {
    assert!(patch_key("19.10") > patch_key("19.2"));
    assert!(patch_key("19.2b") > patch_key("19.2a"));
    assert!(patch_key("19.2a") > patch_key("19.2"));
    assert!(patch_key("19.bad").is_none());
    assert!(patch_key("19.2/untrusted").is_none());
}

#[test]
fn failed_or_older_updates_cannot_replace_current_dataset() {
    let d = current_dataset();
    let mut old = d.clone();
    old.patch = "19.0".into();
    assert!(is_older(&old, &d));
    assert_eq!(preferred_dataset(Some(old)).patch, d.patch);
    assert!(parse_dataset("{bad}").is_err());
    let mut broken = serde_json::to_value(&d).unwrap();
    broken["comps"][0]["carry"] = "unknown".into();
    assert!(parse_dataset(&broken.to_string()).is_err());
}

#[test]
fn newer_patch_needs_new_session_while_same_patch_preserves_board() {
    let d = current_dataset();
    let s = GameState::example(&d);
    let mut update = d.clone();
    update.updated_at = "2099-01-01T00:00:00Z".into();
    validate_state(&s, &update).unwrap();
    update.patch = "19.99".into();
    assert!(validate_state(&s, &update).is_err());
}

#[test]
fn missing_source_tier_does_not_become_a_fake_s_tier() {
    let mut d = current_dataset();
    let mut s = GameState::empty(&d);
    d.augments[0].tier = "?".into();
    d.augments[0].tags.clear();
    s.offered_augments = vec![d.augments[0].id.clone()];
    let result = rank_augments(&s, &d);
    assert_eq!(result[0].score, 0.0);
    assert!(result[0].reasons[0].contains("chưa có tier"));
}
