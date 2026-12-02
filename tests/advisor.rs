use flex_tft::{
    data::{demo_dataset, validate_dataset, validate_state},
    engine::*,
    model::*,
    storage,
};

#[test]
fn bundled_data_and_example_are_consistent() {
    let d = demo_dataset();
    validate_dataset(&d).unwrap();
    validate_state(&GameState::demo(&d), &d).unwrap();
}

#[test]
fn recipes_never_spend_the_same_component_twice() {
    let d = demo_dataset();
    let c = d.comps.iter().find(|c| c.id == "automata").unwrap();
    // Rageblade and Archangel both need this single rod; at most one is possible.
    let crafted = craftable_items(c, &[Component::Bow, Component::Rod, Component::Tear], &d);
    assert_eq!(crafted.len(), 1);
}

#[test]
fn identical_parts_require_two_copies() {
    let d = demo_dataset();
    let mut c = d.comps[0].clone();
    c.items = vec!["deathblade".into()];
    assert!(craftable_items(&c, &[Component::Sword], &d).is_empty());
    assert_eq!(
        craftable_items(&c, &[Component::Sword, Component::Sword], &d).len(),
        1
    );
}

#[test]
fn recipe_search_finds_the_largest_feasible_set() {
    let d = demo_dataset();
    let mut c = d.comps[0].clone();
    c.items = vec!["rageblade".into(), "shojin".into(), "archangel".into()];
    let result = craftable_items(
        &c,
        &[
            Component::Bow,
            Component::Rod,
            Component::Sword,
            Component::Tear,
        ],
        &d,
    );
    assert_eq!(result.len(), 2);
    assert!(result.contains(&"rageblade".into()));
    assert!(result.contains(&"shojin".into()));
}

#[test]
fn duplicate_champions_do_not_double_count_traits() {
    let d = demo_dataset();
    let ts = traits(&[Unit::new("amumu"), Unit::new("amumu")], &d);
    let automata = ts.iter().find(|t| t.name == "Cỗ Máy Tự Động").unwrap();
    assert_eq!(automata.count, 1);
    assert_eq!(automata.active, 0);
}

#[test]
fn emissary_deactivates_between_one_and_four() {
    let d = demo_dataset();
    let ts = traits(&[Unit::new("garen"), Unit::new("tristana")], &d);
    assert_eq!(ts.iter().find(|t| t.name == "Sứ Giả").unwrap().active, 0);
}

#[test]
fn shop_units_are_not_owned_and_bench_units_are() {
    let d = demo_dataset();
    let mut s = GameState::empty(&d);
    s.shop = vec![Unit::new("kogmaw")];
    let before = rank_comps(&s, &d);
    assert!(!before
        .iter()
        .find(|a| a.comp_id == "automata")
        .unwrap()
        .owned
        .contains(&"kogmaw".into()));
    s.bench = s.shop.clone();
    assert!(rank_comps(&s, &d)
        .iter()
        .find(|a| a.comp_id == "automata")
        .unwrap()
        .owned
        .contains(&"kogmaw".into()));
}

#[test]
fn matching_units_and_items_raise_comp_score() {
    let d = demo_dataset();
    let mut s = GameState::empty(&d);
    let score = |s: &GameState| {
        rank_comps(s, &d)
            .into_iter()
            .find(|a| a.comp_id == "automata")
            .unwrap()
            .score
    };
    let before = score(&s);
    s.board = vec![Unit::new("amumu"), Unit::new("kogmaw")];
    s.components = vec![Component::Bow, Component::Rod];
    assert!(score(&s) > before + 10.0);
}

#[test]
fn contest_penalty_is_applied_to_the_marked_comp() {
    let d = demo_dataset();
    let mut s = GameState::demo(&d);
    let before = rank_comps(&s, &d)
        .into_iter()
        .find(|a| a.comp_id == "automata")
        .unwrap()
        .score;
    s.contested_comps.push("automata".into());
    let after = rank_comps(&s, &d)
        .into_iter()
        .find(|a| a.comp_id == "automata")
        .unwrap()
        .score;
    assert!((before - after - 10.0).abs() < 0.001);
}

#[test]
fn low_health_overrides_loss_streak_plan() {
    let d = demo_dataset();
    let mut s = GameState::empty(&d);
    s.hp = 25;
    s.strategy = Strategy::LoseStreak;
    s.streak = -4;
    assert_eq!(economy(&s).title, "Ưu tiên sống sót");
    s.hp = 80;
    assert_eq!(economy(&s).title, "Tích kinh tế, giữ lựa chọn mở");
    s.stage = 5;
    assert_eq!(economy(&s).title, "Đánh giá lại kế hoạch chuỗi thua");
}

#[test]
fn interest_caps_at_five() {
    let d = demo_dataset();
    let mut s = GameState::empty(&d);
    s.gold = 99;
    assert_eq!(economy(&s).interest, 5);
    s.gold = 29;
    assert_eq!(economy(&s).interest, 2);
}

#[test]
fn bench_swap_preserves_units_and_gold_even_when_bench_full() {
    let d = demo_dataset();
    let mut s = GameState::empty(&d);
    s.board = vec![Unit::new("darius")];
    s.bench = vec![Unit::new("illaoi"); 9];
    let n = apply_action(
        &s,
        &Action::Bench {
            index: 0,
            replace: Some(0),
        },
        &d,
    )
    .unwrap();
    assert_eq!(n.board[0].id, "illaoi");
    assert_eq!(n.bench[0].id, "darius");
    assert_eq!(n.bench.len(), 9);
    assert_eq!(n.gold, s.gold);
}

#[test]
fn shopping_deducts_gold_and_keeps_replaced_unit() {
    let d = demo_dataset();
    let mut s = GameState::empty(&d);
    s.board = vec![Unit::new("darius")];
    s.shop = vec![Unit::new("illaoi")];
    s.gold = 10;
    let n = apply_action(
        &s,
        &Action::Shop {
            index: 0,
            replace: Some(0),
        },
        &d,
    )
    .unwrap();
    assert_eq!(n.gold, 6);
    assert!(n.shop.is_empty());
    assert_eq!(n.board[0].id, "illaoi");
    assert_eq!(n.bench[0].id, "darius");
    assert_eq!(s.gold, 10); // simulations must not mutate the input
}

#[test]
fn illegal_actions_are_rejected_without_mutating_input() {
    let d = demo_dataset();
    let mut s = GameState::empty(&d);
    s.shop = vec![Unit::new("illaoi")];
    s.gold = 3;
    assert!(apply_action(
        &s,
        &Action::Shop {
            index: 0,
            replace: None
        },
        &d
    )
    .is_err());
    s.gold = 10;
    s.board = vec![Unit::new("amumu"); 4];
    assert!(apply_action(
        &s,
        &Action::Shop {
            index: 0,
            replace: None
        },
        &d
    )
    .is_err());
    s.bench = vec![Unit::new("amumu"); 9];
    assert!(apply_action(
        &s,
        &Action::Shop {
            index: 0,
            replace: Some(0)
        },
        &d
    )
    .is_err());
    assert!(apply_action(
        &s,
        &Action::Bench {
            index: 99,
            replace: Some(0)
        },
        &d
    )
    .is_err());
}

#[test]
fn starred_frontline_is_not_dropped_for_expensive_one_star_without_benefit() {
    let d = demo_dataset();
    let mut s = GameState::empty(&d);
    s.level = 2;
    s.board = vec![
        Unit {
            id: "amumu".into(),
            stars: 3,
        },
        Unit {
            id: "darius".into(),
            stars: 3,
        },
    ];
    s.bench = vec![Unit::new("illaoi")];
    assert!(recommend_moves(&s, &d).is_empty());
}

#[test]
fn every_recommended_move_is_legal_and_increases_proxy_strength() {
    let d = demo_dataset();
    let s = GameState::demo(&d);
    for m in recommend_moves(&s, &d) {
        let n = apply_action(&s, &m.action, &d).unwrap();
        validate_state(&n, &d).unwrap();
        assert!(board_power(&n.board, &d) > board_power(&s.board, &d));
    }
}

#[test]
fn combat_augment_becomes_more_valuable_at_low_health() {
    let d = demo_dataset();
    let mut s = GameState::demo(&d);
    let high = rank_augments(&s, &d)
        .into_iter()
        .find(|a| a.id == "combat_training")
        .unwrap()
        .score;
    s.hp = 20;
    let low = rank_augments(&s, &d)
        .into_iter()
        .find(|a| a.id == "combat_training")
        .unwrap()
        .score;
    assert!(low > high);
}

#[test]
fn bad_references_and_oversized_search_inputs_are_rejected() {
    let mut d = demo_dataset();
    d.comps[0].carry = "does-not-exist".into();
    assert!(validate_dataset(&d).is_err());
    let mut d = demo_dataset();
    d.comps[0].items = vec!["rageblade".into(); 4];
    assert!(validate_dataset(&d).is_err());
    let mut d = demo_dataset();
    d.traits[0].breakpoints = vec![4, 2];
    assert!(validate_dataset(&d).is_err());
}

#[test]
fn state_cannot_mix_patches_or_contain_unknown_units() {
    let d = demo_dataset();
    let mut s = GameState::empty(&d);
    s.dataset_patch = "other".into();
    assert!(validate_state(&s, &d).is_err());
    s.dataset_patch = d.patch.clone();
    s.board.push(Unit::new("unknown"));
    assert!(validate_state(&s, &d).is_err());
}

#[test]
fn saving_overwriting_and_loading_roundtrip() {
    let d = demo_dataset();
    let mut s = GameState::demo(&d);
    let dir = std::env::temp_dir().join(format!("flex-tft-test-{}", std::process::id()));
    let path = dir.join("session.json");
    storage::save_state(&path, &s, &d).unwrap();
    s.gold = 13;
    storage::save_state(&path, &s, &d).unwrap();
    let loaded = storage::load_state(&path, &d).unwrap();
    assert_eq!(loaded.gold, 13);
    assert_eq!(loaded.board, s.board);
    assert!(!path.with_extension("json.tmp").exists());
    std::fs::write(&path, "{}").unwrap();
    assert!(storage::load_state(&path, &d).is_err());
    std::fs::remove_dir_all(dir).unwrap();
}
