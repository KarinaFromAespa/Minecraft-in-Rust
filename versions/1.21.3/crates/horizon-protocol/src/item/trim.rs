//! Direct ArmorTrim holders, using the existing stream holder convention.
use crate::{
    Result,
    buf::{Reader, Writer},
};
use horizon_world::nbt::Tag;

#[derive(Clone, Debug, PartialEq)]
pub enum TrimHolder<T> {
    Id(i32),
    Direct(T),
}
/// `TrimMaterial` in its 1.21.3 direct form: vanilla 1.21.3's record is
/// (asset name, ingredient, item model index, override armor materials,
/// description). 1.21.4 dropped the float and renamed the map to
/// `overrideArmorAssets`, so the 1.21.4 form must not be read here.
#[derive(Clone, Debug, PartialEq)]
pub struct TrimMaterial {
    pub asset_name: String,
    /// The ingredient's `minecraft:item` registry id: `holderRegistry`
    /// writes the id itself, never a direct item.
    pub ingredient: i32,
    pub item_model_index: f32,
    /// `(armor material id, palette suffix)` pairs, in stream order.
    pub override_armor_materials: Vec<(String, String)>,
    pub description: Tag,
}
/// `TrimPattern` in its 1.21.3 direct form: (asset id, template item,
/// description, decal).
#[derive(Clone, Debug, PartialEq)]
pub struct TrimPattern {
    pub asset_id: String,
    /// The template item's `minecraft:item` registry id.
    pub template_item: i32,
    pub description: Tag,
    pub decal: bool,
}
impl<T> TrimHolder<T> {
    pub(super) fn read(
        r: &mut Reader,
        direct: impl FnOnce(&mut Reader) -> Result<T>,
    ) -> Result<Self> {
        match r.varint()? {
            0 => Ok(Self::Direct(direct(r)?)),
            ..0 => Err(crate::Error::new("negative holder id")),
            id => Ok(Self::Id(id - 1)),
        }
    }
    pub(super) fn write(&self, w: &mut Writer, direct: impl FnOnce(&T, &mut Writer)) {
        match self {
            Self::Id(id) => w.varint(id + 1),
            Self::Direct(value) => {
                w.varint(0);
                direct(value, w);
            }
        }
    }
}
impl TrimMaterial {
    pub(super) fn read(r: &mut Reader) -> Result<Self> {
        let asset_name = r.string(32767)?;
        let ingredient = r.varint()?;
        let item_model_index = r.f32()?;
        let n = r.count(r.remaining())?;
        let mut override_armor_materials = Vec::with_capacity(n);
        for _ in 0..n {
            override_armor_materials.push((r.string(32767)?, r.string(32767)?));
        }
        Ok(Self {
            asset_name,
            ingredient,
            item_model_index,
            override_armor_materials,
            description: r.nbt()?,
        })
    }
    pub(super) fn write(&self, w: &mut Writer) {
        w.string(&self.asset_name);
        w.varint(self.ingredient);
        w.f32(self.item_model_index);
        w.varint(self.override_armor_materials.len() as i32);
        for (key, value) in &self.override_armor_materials {
            w.string(key);
            w.string(value);
        }
        w.nbt(&self.description);
    }
}
impl TrimPattern {
    pub(super) fn read(r: &mut Reader) -> Result<Self> {
        Ok(Self {
            asset_id: r.string(32767)?,
            template_item: r.varint()?,
            description: r.nbt()?,
            decal: r.bool()?,
        })
    }
    pub(super) fn write(&self, w: &mut Writer) {
        w.string(&self.asset_id);
        w.varint(self.template_item);
        w.nbt(&self.description);
        w.bool(self.decal);
    }
}
