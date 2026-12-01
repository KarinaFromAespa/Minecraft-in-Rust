use super::*;
use serde_json::json;

#[test]
fn identifier_adds_default_namespace() {
    assert_eq!(identifier("stone").unwrap(), "minecraft:stone");
    assert_eq!(identifier("a:b").unwrap(), "a:b");
}

#[test]
fn positive_modulo_wraps_negatives() {
    assert!((positive_modulo(-0.25, 1.0) - 0.75).abs() < 1e-6);
    assert!((positive_modulo(1.5, 1.0) - 0.5).abs() < 1e-6);
}

#[test]
fn display_context_names_round_trip() {
    for name in ["gui", "ground", "fixed", "head"] {
        assert_eq!(DisplayContext::by_name(name).unwrap().name(), name);
    }
}

#[test]
fn overrides_decode_from_the_old_predicate_form() {
    let definition = ClientItem::decode_with_base(
        &serde_json::from_str(
            r#"{"overrides": [
                {"predicate": {"minecraft:damaged": 1}, "model": "item/diamond_sword_damaged"},
                {"predicate": {"minecraft:custom_model_data": 3, "minecraft:angle": 0.5}, "model": "minecraft:item/custom"}
            ]}"#,
        )
        .unwrap(),
        "minecraft:item/diamond_sword",
    )
    .unwrap();
    assert_eq!(definition.base, "minecraft:item/diamond_sword");
    assert_eq!(definition.overrides.len(), 2);
    assert_eq!(
        definition.overrides[0].predicates,
        vec![("minecraft:damaged".to_owned(), 1.0)]
    );
    assert_eq!(
        definition.overrides[1].predicates,
        vec![
            ("minecraft:angle".to_owned(), 0.5),
            ("minecraft:custom_model_data".to_owned(), 3.0),
        ]
    );
    // No `overrides` key is a plain generated model.
    let plain = ClientItem::decode_with_base(
        &serde_json::from_str(r#"{"parent": "item/generated"}"#).unwrap(),
        "minecraft:item/stick",
    )
    .unwrap();
    assert!(plain.overrides.is_empty());
    // `GsonHelper` reads the model id: a number model stringifies
    // (`42` -> `minecraft:42`), as vanilla's `ItemOverride$Deserializer`
    // does. A threshold, by contrast, must be a JSON number:
    // `convertToFloat(JsonElement, String)` rejects strings, even numeric
    // ones, so a string threshold fails the decode on both sides.
    let gson = ClientItem::decode_with_base(
        &serde_json::from_str(
            r#"{"overrides": [{"predicate": {"minecraft:damaged": 1}, "model": 42}]}"#,
        )
        .unwrap(),
        "minecraft:item/stick",
    )
    .unwrap();
    assert_eq!(gson.overrides.len(), 1);
    assert_eq!(gson.overrides[0].model, "minecraft:42");
    assert_eq!(
        gson.overrides[0].predicates,
        vec![("minecraft:damaged".to_owned(), 1.0)]
    );
    assert!(
        ClientItem::decode(
            &serde_json::from_str(
                r#"{"overrides": [{"predicate": {"minecraft:damaged": "0.5"}, "model": "item/x"}]}"#,
            )
            .unwrap()
        )
        .is_err()
    );
    // A missing model, a missing predicate, a non-numeric threshold and a
    // bad predicate id all fail the decode.
    for json in [
        r#"{"overrides": [{"predicate": {"minecraft:damaged": 1}}]}"#,
        r#"{"overrides": [{"model": "item/x"}]}"#,
        r#"{"overrides": [{"predicate": {"minecraft:damaged": "high"}, "model": "item/x"}]}"#,
        r#"{"overrides": [{"predicate": {"Bad Name": 1}, "model": "item/x"}]}"#,
    ] {
        assert!(
            ClientItem::decode(&serde_json::from_str(json).unwrap()).is_err(),
            "{json}"
        );
    }
}

#[test]
fn last_matching_override_wins_and_an_unregistered_property_never_matches() {
    let definition = ClientItem::decode_with_base(
        &serde_json::from_str(
            r#"{"overrides": [
                {"predicate": {"minecraft:damaged": 1}, "model": "minecraft:item/damaged"},
                {"predicate": {"minecraft:damaged": 0.5}, "model": "minecraft:item/half"},
                {"predicate": {"minecraft:unknown_property": 0}, "model": "minecraft:item/never"}
            ]}"#,
        )
        .unwrap(),
        "minecraft:item/diamond_sword",
    )
    .unwrap();
    let mut models = ItemModels::default();
    models
        .definitions
        .insert("minecraft:item/diamond_sword".into(), definition);
    models.prototypes.insert(
        "minecraft:diamond_sword".into(),
        Components::from_iter([
            (
                "minecraft:item_model".into(),
                json!("minecraft:item/diamond_sword"),
            ),
            ("minecraft:max_damage".into(), json!(1561)),
            ("minecraft:damage".into(), json!(0)),
        ]),
    );
    let context = Context {
        display: DisplayContext::Gui,
        owner: None,
        level: None,
        seed: 0,
    };
    let chosen = |stack: &StackView| {
        let resolved = models.resolve(stack, &context, &NoEnv);
        assert_eq!(resolved.layers.len(), 1);
        let LayerContent::Model { model } = &resolved.layers[0].content else {
            panic!("expected model leaf")
        };
        model.clone()
    };
    let mut stack = StackView::new("minecraft:diamond_sword", 1);
    // Undamaged: no predicate holds, not even the unregistered one at 0
    // (an unregistered property evaluates to negative infinity).
    assert_eq!(chosen(&stack), "minecraft:item/diamond_sword");
    // Damaged: the last matching override wins, though both damaged
    // overrides hold.
    stack
        .patch
        .insert("minecraft:damage".into(), Some(json!(5)));
    assert_eq!(chosen(&stack), "minecraft:item/half");
}

#[test]
fn custom_model_data_is_zero_without_the_component() {
    // Vanilla `ItemProperties.lambda$static$7` reads the property with
    // `getOrDefault(CUSTOM_MODEL_DATA, DEFAULT)`, so a stack without the
    // component evaluates to 0: an override at threshold 0 matches it,
    // while a stack carrying -1 does not. (The 1.21.4
    // `CustomModelDataProperty` boolean-flag form does not exist in
    // 1.21.3.)
    let definition = ClientItem::decode_with_base(
        &serde_json::from_str(
            r#"{"overrides": [
                {"predicate": {"minecraft:custom_model_data": 0}, "model": "minecraft:item/zero"}
            ]}"#,
        )
        .unwrap(),
        "minecraft:item/stick",
    )
    .unwrap();
    let mut models = ItemModels::default();
    models
        .definitions
        .insert("minecraft:item/stick".into(), definition);
    models.prototypes.insert(
        "minecraft:stick".into(),
        Components::from_iter([("minecraft:item_model".into(), json!("minecraft:item/stick"))]),
    );
    let context = Context {
        display: DisplayContext::Gui,
        owner: None,
        level: None,
        seed: 0,
    };
    let chosen = |stack: &StackView| {
        let resolved = models.resolve(stack, &context, &NoEnv);
        assert_eq!(resolved.layers.len(), 1);
        let LayerContent::Model { model } = &resolved.layers[0].content else {
            panic!("expected model leaf")
        };
        model.clone()
    };
    // No component at all: the property reads 0, so threshold 0 holds.
    let stack = StackView::new("minecraft:stick", 1);
    assert_eq!(chosen(&stack), "minecraft:item/zero");
    let mut stack = StackView::new("minecraft:stick", 1);
    stack
        .patch
        .insert("minecraft:custom_model_data".into(), Some(json!(-1)));
    assert_eq!(chosen(&stack), "minecraft:item/stick");
    stack
        .patch
        .insert("minecraft:custom_model_data".into(), Some(json!(0)));
    assert_eq!(chosen(&stack), "minecraft:item/zero");
    stack
        .patch
        .insert("minecraft:custom_model_data".into(), Some(json!(3)));
    assert_eq!(chosen(&stack), "minecraft:item/zero");
}

#[test]
fn a_mods_override_predicate_is_evaluated_per_stack() {
    struct Env;
    impl ItemEnv for Env {
        fn item_model_property(&self, property: &str, stack: &StackView) -> bool {
            assert_eq!(property, "example:charged");
            stack.count > 1 && stack.patch.get("example:charged") == Some(&Some(Value::Bool(true)))
        }
    }
    let definition = ClientItem::decode_with_base(
        &serde_json::from_str(
            r#"{"overrides": [
                {"predicate": {"example:charged": 1}, "model": "example:item/charged"}
            ]}"#,
        )
        .unwrap(),
        "example:item/tool",
    )
    .unwrap();
    let mut models = ItemModels::default();
    models
        .definitions
        .insert("example:item/tool".into(), definition);
    models.prototypes.insert(
        "example:tool".into(),
        BTreeMap::from([(
            "minecraft:item_model".into(),
            Value::String("example:item/tool".into()),
        )]),
    );
    let context = Context {
        display: DisplayContext::Gui,
        owner: None,
        level: None,
        seed: 0,
    };
    let mut stack = StackView::new("example:tool", 1);
    let chosen = |stack: &StackView, env: &dyn ItemEnv| {
        let resolved = models.resolve(stack, &context, env);
        assert_eq!(resolved.layers.len(), 1);
        let LayerContent::Model { model } = &resolved.layers[0].content else {
            panic!("expected model leaf")
        };
        model.clone()
    };
    assert_eq!(chosen(&stack, &NoEnv), "example:item/tool");
    assert_eq!(chosen(&stack, &Env), "example:item/tool");
    stack
        .patch
        .insert("example:charged".into(), Some(Value::Bool(true)));
    assert_eq!(chosen(&stack, &Env), "example:item/tool");
    stack.count = 2;
    assert_eq!(chosen(&stack, &Env), "example:item/charged");
    assert_eq!(chosen(&stack, &NoEnv), "example:item/tool");
    stack.patch.insert("example:charged".into(), None);
    assert_eq!(chosen(&stack, &Env), "example:item/tool");
}

#[test]
fn item_tints_come_from_the_item_not_the_model() {
    let definition = ClientItem::decode_with_base(
        &serde_json::from_str(r#"{"parent": "item/generated"}"#).unwrap(),
        "minecraft:item/potion",
    )
    .unwrap();
    let mut models = ItemModels::default();
    models
        .definitions
        .insert("minecraft:item/potion".into(), definition);
    models.prototypes.insert(
        "minecraft:potion".into(),
        Components::from_iter([
            (
                "minecraft:item_model".into(),
                json!("minecraft:item/potion"),
            ),
            (
                "minecraft:potion_contents".into(),
                json!({"custom_color": 0x3039}),
            ),
        ]),
    );
    let context = Context {
        display: DisplayContext::Gui,
        owner: None,
        level: None,
        seed: 0,
    };
    let stack = StackView::new("minecraft:potion", 1);
    let resolved = models.resolve(&stack, &context, &NoEnv);
    assert_eq!(resolved.layers.len(), 1);
    // The custom colour, opaque: `ItemColors`' potion tint.
    assert_eq!(resolved.layers[0].tints, vec![0xFF00_3039_u32 as i32]);
    // A spawn egg carries both colours from the code table.
    let egg = ClientItem::decode_with_base(
        &serde_json::from_str(r#"{"parent": "item/generated"}"#).unwrap(),
        "minecraft:item/zombie_spawn_egg",
    )
    .unwrap();
    models
        .definitions
        .insert("minecraft:item/zombie_spawn_egg".into(), egg);
    models.prototypes.insert(
        "minecraft:zombie_spawn_egg".into(),
        Components::from_iter([(
            "minecraft:item_model".into(),
            json!("minecraft:item/zombie_spawn_egg"),
        )]),
    );
    let stack = StackView::new("minecraft:zombie_spawn_egg", 1);
    let resolved = models.resolve(&stack, &context, &NoEnv);
    assert_eq!(
        resolved.layers[0].tints,
        vec![opaque(44_975), opaque(7_969_893)]
    );
}

#[test]
fn item_tints_for_leaves_vine_lily_pad_and_uncoloured_map_follow_1_21_3() {
    let definition = ClientItem::decode_with_base(
        &serde_json::from_str(r#"{"parent": "item/generated"}"#).unwrap(),
        "minecraft:item/leaf",
    )
    .unwrap();
    let mut models = ItemModels::default();
    models
        .definitions
        .insert("minecraft:item/leaf".into(), definition);
    let context = Context {
        display: DisplayContext::Gui,
        owner: None,
        level: None,
        seed: 0,
    };
    // `ItemColors` delegates these to `BlockColors` with a null level:
    // foliage default for oak/jungle/acacia/dark-oak leaves and vines,
    // evergreen for spruce, birch for birch, the null-level value for
    // lily pads, mangrove already pinned by its own constant.
    for (item, expected) in [
        ("minecraft:oak_leaves", vec![-12_012_264]),
        ("minecraft:jungle_leaves", vec![-12_012_264]),
        ("minecraft:acacia_leaves", vec![-12_012_264]),
        ("minecraft:dark_oak_leaves", vec![-12_012_264]),
        ("minecraft:vine", vec![-12_012_264]),
        ("minecraft:spruce_leaves", vec![-10_380_959]),
        ("minecraft:birch_leaves", vec![-8_345_771]),
        ("minecraft:lily_pad", vec![-9_321_636]),
        ("minecraft:mangrove_leaves", vec![-7_158_200]),
    ] {
        models.prototypes.insert(
            item.into(),
            Components::from_iter([("minecraft:item_model".into(), json!("minecraft:item/leaf"))]),
        );
        let stack = StackView::new(item, 1);
        let resolved = models.resolve(&stack, &context, &NoEnv);
        assert_eq!(resolved.layers.len(), 1);
        assert_eq!(resolved.layers[0].tints, expected, "{item}");
    }
    // A filled map with no map_color: `MapItemColor.DEFAULT`, opaque.
    models.prototypes.insert(
        "minecraft:filled_map".into(),
        Components::from_iter([("minecraft:item_model".into(), json!("minecraft:item/leaf"))]),
    );
    let stack = StackView::new("minecraft:filled_map", 1);
    let resolved = models.resolve(&stack, &context, &NoEnv);
    assert_eq!(resolved.layers[0].tints, vec![-1, opaque(4_603_950)]);
}

#[test]
fn a_patched_stack_reads_its_patch_over_its_items_defaults() {
    let mut models = ItemModels::default();
    models.prototypes.insert(
        "minecraft:diamond_sword".into(),
        Components::from_iter([
            (
                "minecraft:item_model".into(),
                json!("minecraft:diamond_sword"),
            ),
            ("minecraft:max_damage".into(), json!(1561)),
            ("minecraft:rarity".into(), json!("common")),
        ]),
    );
    let mut stack = StackView::new("minecraft:diamond_sword", 1);
    stack.patch.insert(
        "minecraft:enchantments".into(),
        Some(json!({"minecraft:sharpness": 5})),
    );
    stack
        .patch
        .insert("minecraft:rarity".into(), Some(json!("rare")));
    stack.patch.insert("minecraft:max_damage".into(), None);
    let view = models.components_view(&stack);
    assert_eq!(view.get("minecraft:rarity"), Some(&json!("rare")));
    assert_eq!(view.get("minecraft:max_damage"), None, "a removed default");
    assert_eq!(
        view.get("minecraft:item_model"),
        Some(&json!("minecraft:diamond_sword"))
    );
    assert!(view.contains_key("minecraft:enchantments"));
    assert!(!view.contains_key("minecraft:custom_name"));
    // Every key reads as the merged map has it.
    let merged = models.components(&stack);
    for key in [
        "minecraft:rarity",
        "minecraft:max_damage",
        "minecraft:item_model",
        "minecraft:enchantments",
        "minecraft:custom_name",
    ] {
        assert_eq!(view.get(key), merged.get(key), "{key}");
    }
    assert_eq!(view.to_map(), *merged);
}
