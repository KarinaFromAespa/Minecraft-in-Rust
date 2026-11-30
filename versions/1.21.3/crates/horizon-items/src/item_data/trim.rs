//! ArmorTrim's two registry holders: names or actual inline definitions.
use horizon_world::nbt::Tag;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub enum Holder<T> {
    Named(Arc<str>),
    Direct(T),
}
impl<T> From<Arc<str>> for Holder<T> {
    fn from(name: Arc<str>) -> Self {
        Self::Named(name)
    }
}
impl<T> From<&str> for Holder<T> {
    fn from(name: &str) -> Self {
        Self::Named(name.into())
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Material {
    /// `TrimMaterial.assetName`: the registry path, without a namespace
    /// (vanilla 1.21.3's `asset_name`, e.g. `"gold"`).
    pub asset_name: Arc<str>,
    /// `TrimMaterial.ingredient`: the item id (vanilla 1.21.3's `ingredient`,
    /// e.g. `"minecraft:gold_ingot"`); resolved to a registry id on the wire.
    pub ingredient: Arc<str>,
    /// `TrimMaterial.itemModelIndex` (vanilla 1.21.3's required float, e.g.
    /// `0.6` for gold). 1.21.4 dropped this field; it must be read here.
    pub item_model_index: f32,
    /// `TrimMaterial.overrideArmorMaterials`: `(armor material id, palette
    /// suffix)` pairs (vanilla 1.21.3's optional map, empty when absent).
    pub override_armor_materials: Vec<(Arc<str>, Arc<str>)>,
    pub description: Tag,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Pattern {
    pub asset_id: Arc<str>,
    /// `TrimPattern.templateItem`: the template item id (vanilla 1.21.3's
    /// `template_item`, e.g. `"minecraft:coast_armor_trim_smithing_template"`).
    pub template_item: Arc<str>,
    pub description: Tag,
    pub decal: bool,
}
pub type Trim = (Holder<Material>, Holder<Pattern>);

/// Existing named-only consumers keep their old behavior without inventing
/// registry names for direct holders.
pub fn named(trim: &Trim) -> Option<(&str, &str)> {
    match trim {
        (Holder::Named(material), Holder::Named(pattern)) => Some((material, pattern)),
        _ => None,
    }
}
fn name(tag: &Tag) -> Option<Arc<str>> {
    match tag {
        Tag::String(s) => Some(s.to_string_lossy().into()),
        _ => None,
    }
}
fn description(tag: &Tag) -> Option<Tag> {
    super::read_text(tag)?;
    Some(super::collapsed_text(tag.clone()))
}
/// A trim holder from its codec: a registry name or the inline definition.
fn holder<T>(tag: &Tag, direct: impl FnOnce(&Tag) -> Option<T>) -> Option<Holder<T>> {
    if let Some(name) = name(tag) {
        Some(Holder::Named(name))
    } else {
        direct(tag).map(Holder::Direct)
    }
}
fn float(tag: &Tag) -> Option<f32> {
    match tag {
        Tag::Float(bits) => Some(f32::from_bits(*bits)),
        _ => None,
    }
}
fn overrides(tag: &Tag) -> Vec<(Arc<str>, Arc<str>)> {
    match tag {
        Tag::Compound(map) => map
            .iter()
            .filter_map(|(k, v)| {
                let key: Arc<str> = k.to_string_lossy().into();
                let value = name(v)?;
                Some((key, value))
            })
            .collect(),
        _ => Vec::new(),
    }
}
pub fn material_from_nbt(tag: &Tag) -> Option<Holder<Material>> {
    holder(tag, |tag| {
        Some(Material {
            asset_name: name(tag.get("asset_name")?)?,
            ingredient: name(tag.get("ingredient")?)?,
            item_model_index: float(tag.get("item_model_index")?)?,
            override_armor_materials: tag
                .get("override_armor_materials")
                .map(overrides)
                .unwrap_or_default(),
            description: description(tag.get("description")?)?,
        })
    })
}
pub fn pattern_from_nbt(tag: &Tag) -> Option<Holder<Pattern>> {
    holder(tag, |tag| {
        Some(Pattern {
            asset_id: name(tag.get("asset_id")?)?,
            template_item: name(tag.get("template_item")?)?,
            description: description(tag.get("description")?)?,
            decal: matches!(tag.get("decal"), Some(Tag::Byte(v)) if *v != 0),
        })
    })
}
pub fn from_nbt(tag: &Tag) -> Option<Trim> {
    Some((
        material_from_nbt(tag.get("material")?)?,
        pattern_from_nbt(tag.get("pattern")?)?,
    ))
}
pub fn to_nbt(trim: &Trim) -> Tag {
    let material = match &trim.0 {
        Holder::Named(name) => Tag::String((&**name).into()),
        Holder::Direct(value) => {
            // `TrimMaterial.DIRECT_CODEC`: asset_name, ingredient,
            // item_model_index (required), override_armor_materials
            // (absent when empty), description.
            let mut fields: Vec<(&str, Tag)> = vec![
                ("asset_name", Tag::String((&*value.asset_name).into())),
                ("ingredient", Tag::String((&*value.ingredient).into())),
                ("item_model_index", Tag::Float(value.item_model_index.to_bits())),
            ];
            if !value.override_armor_materials.is_empty() {
                fields.push((
                    "override_armor_materials",
                    Tag::compound(
                        value
                            .override_armor_materials
                            .iter()
                            .map(|(k, v)| (&**k, Tag::String((&**v).into())))
                            .collect::<Vec<_>>(),
                    ),
                ));
            }
            fields.push(("description", value.description.clone()));
            Tag::compound(fields)
        }
    };
    let pattern = match &trim.1 {
        Holder::Named(name) => Tag::String((&**name).into()),
        Holder::Direct(value) => Tag::compound([
            ("asset_id", Tag::String((&*value.asset_id).into())),
            ("template_item", Tag::String((&*value.template_item).into())),
            ("description", value.description.clone()),
            ("decal", Tag::Byte(i8::from(value.decal))),
        ]),
    };
    Tag::compound([("material", material), ("pattern", pattern)])
}
