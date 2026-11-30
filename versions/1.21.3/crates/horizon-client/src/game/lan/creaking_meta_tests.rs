// `lan.rs`'s tests (included: that file may not grow).

/// A heart-bound creaking's synched data, whether the host spawned it as a
/// plain creaking or as the transient (`CreakingTransient` is the same class):
/// CAN_MOVE (16) and IS_ACTIVE (17) go out with the transient's id too.
#[test]
fn a_transient_creaking_syncs_can_move_and_is_active() {
    let root = std::env::temp_dir().join(format!("horizon-transient-meta-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join("entity-types.json"),
        r#"{"minecraft:creaking":{"width":0.6,"height":2.7,"eye_height":2.4,"category":"monster","fire_immune":false,"attributes":{"minecraft:max_health":1.0}}}"#,
    )
    .unwrap();
    let types = horizon_client::mobs::MobTypes::load_for_server(&root).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    let kind = std::sync::Arc::new(types.types["minecraft:creaking_transient"].clone());
    let at = horizon_core::geometry::Vec3::new(0.5, 64.0, 0.5);
    let mut m = Mob::new(1, kind, at, 0.0);
    let hub = meta_hub("CreakingMetaTest");
    let meta_of = |m: &Mob| {
        let (mut meta, mut defaults) = (Vec::new(), Vec::new());
        super::mob_meta(m, &hub, None, 0, &mut meta, &mut defaults);
        (meta, defaults)
    };

    // A frozen, active transient: CAN_MOVE false, IS_ACTIVE true.
    m.extra.flag = true;
    m.extra.flag2 = true;
    let (meta, defaults) = meta_of(&m);
    assert!(
        meta.contains(&(16, serializer::BOOLEAN, Value::Bool(false))),
        "{meta:?}"
    );
    assert!(
        meta.contains(&(17, serializer::BOOLEAN, Value::Bool(true))),
        "{meta:?}"
    );
    assert!(
        defaults.contains(&(16, serializer::BOOLEAN, Value::Bool(true))),
        "{defaults:?}"
    );
    assert!(
        defaults.contains(&(17, serializer::BOOLEAN, Value::Bool(false))),
        "{defaults:?}"
    );

    // A free one at rest sends neither entry.
    m.extra.flag = false;
    m.extra.flag2 = false;
    let (meta, _) = meta_of(&m);
    assert!(meta.iter().all(|e| e.0 != 16 && e.0 != 17), "{meta:?}");
}
