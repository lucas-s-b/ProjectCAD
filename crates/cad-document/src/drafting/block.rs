//! Blocks (CADCraft BLOCK / INSERT): shared definitions of 2D geometry with attributes, placed by `Shape::Insert`
//! entities that keep the placed geometry, refreshed whenever the definition changes.
use crate::document::{Command, Document};
use cad_geometry::{DAffine2, DVec2, Shape};
use serde::{Deserialize, Serialize};

pub type BlockId = u32;

/// An attribute of a block (CADCraft ATTDEF): text whose value each insert sets, at `pos` of the definition.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AttrDef {
    pub tag: String,
    pub default: String,
    pub pos: DVec2,
    pub height: f64,
}

/// A block definition: shapes around its base point, the origin of the definition. Version 30.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlockDef {
    pub id: BlockId,
    pub name: String,
    pub shapes: Vec<Shape>,
    #[serde(default)]
    pub attrs: Vec<AttrDef>,
}

impl BlockDef {
    /// The definition's shapes and attribute texts placed at `pos`, turned by `angle` and scaled by `scale`; an
    /// attribute shows its value from `attrs` (by tag) or its default, and nothing when that is empty.
    pub fn placed(&self, pos: DVec2, scale: f64, angle: f64, attrs: &[(String, String)]) -> Vec<Shape> {
        let m = DAffine2::from_scale_angle_translation(DVec2::splat(scale), angle, pos);
        let mut out: Vec<Shape> = self.shapes.iter().filter_map(|s| s.transformed(&m).ok()).collect();
        for a in &self.attrs {
            let value = attrs.iter().find(|(t, _)| *t == a.tag).map_or(a.default.as_str(), |(_, v)| v.as_str());
            if !value.trim().is_empty() {
                out.push(Shape::Text { pos: m.transform_point2(a.pos), height: a.height * scale, angle, text: value.to_string() });
            }
        }
        out
    }

    /// An insert of this block with the attribute defaults.
    pub fn insert(&self, pos: DVec2, scale: f64, angle: f64) -> Shape {
        let attrs: Vec<(String, String)> = self.attrs.iter().map(|a| (a.tag.clone(), a.default.clone())).collect();
        let shapes = self.placed(pos, scale, angle, &attrs);
        Shape::Insert { block: self.id, pos, scale, angle, attrs, shapes }
    }
}

/// `shape` with its placed geometry rebuilt from `def`, for an insert of that block; None for any other shape.
pub fn refreshed(shape: &Shape, def: &BlockDef) -> Option<Shape> {
    let Shape::Insert { block, pos, scale, angle, attrs, .. } = shape else { return None };
    (*block == def.id).then(|| Shape::Insert {
        block: *block,
        pos: *pos,
        scale: *scale,
        angle: *angle,
        attrs: attrs.clone(),
        shapes: def.placed(*pos, *scale, *angle, attrs),
    })
}

impl Document {
    pub fn blocks(&self) -> impl Iterator<Item = &BlockDef> {
        self.blocks.values()
    }

    pub fn block(&self, id: BlockId) -> Option<&BlockDef> {
        self.blocks.get(&id)
    }

    /// The next free block id.
    pub fn next_block_id(&self) -> BlockId {
        self.blocks.keys().next_back().map_or(1, |k| k + 1)
    }

    /// Commands that refresh every insert of `def` to its (new) geometry: send them with `SetBlock`.
    pub fn refresh_inserts(&self, def: &BlockDef) -> Vec<Command> {
        self.entities().filter_map(|e| refreshed(&e.shape, def).map(|shape| Command::SetShape { id: e.id, shape })).collect()
    }

    /// True when an entity is an insert of `id`.
    pub fn block_in_use(&self, id: BlockId) -> bool {
        self.entities().any(|e| matches!(e.shape, Shape::Insert { block, .. } if block == id))
    }
}

#[cfg(test)]
#[path = "block_tests.rs"]
mod tests;
