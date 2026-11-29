//! Blocks in the app (CADCraft BLOCK / INSERT): Create block from the selection, the Insert block tool, renaming and
//! attribute values in Properties.
use crate::app::CadApp;
use cad_document::{AttrDef, BlockDef, Command, ConstraintId, EntityId};
use cad_geometry::{DVec2, Shape};
use std::collections::BTreeSet;

/// `{TAG}` or `{TAG=default}`: a text that becomes an attribute of a new block; None for any other text.
pub fn attribute_of(text: &str) -> Option<(String, String)> {
    let inner = text.trim().strip_prefix('{')?.strip_suffix('}')?;
    let (tag, default) = inner.split_once('=').unwrap_or((inner, ""));
    let tag = tag.trim();
    (!tag.is_empty() && !tag.contains(char::is_whitespace)).then(|| (tag.to_uppercase(), default.trim().to_string()))
}

/// True for the shapes a block may hold: 2D drafting shapes, no solids, nested blocks or building elements.
fn blockable(s: &Shape) -> bool {
    !s.is_solid()
        && !matches!(s, Shape::Insert { .. } | Shape::Wall(_) | Shape::Opening(_) | Shape::Room(_) | Shape::Slab(_) | Shape::Roof(_) | Shape::Stair(_))
}

impl CadApp {
    /// Makes a block of the selection, its base point at the lower-left corner of the selection, and puts one insert
    /// of it in place of the selection (one undo step). Texts written `{TAG}` or `{TAG=default}` become attributes.
    pub fn create_block(&mut self) {
        let picked: Vec<(EntityId, Shape, u32)> = self
            .selection
            .iter()
            .filter_map(|id| self.doc.get(*id))
            .filter(|e| blockable(&e.shape))
            .map(|e| (e.id, e.shape.clone(), e.layer))
            .collect();
        let Some(layer) = picked.first().map(|p| p.2) else {
            self.status = "Create block: select 2D shapes first".into();
            return;
        };
        let base = picked.iter().map(|p| p.1.bbox().0.truncate()).fold(DVec2::INFINITY, DVec2::min);
        let id = self.doc.next_block_id();
        let mut def = BlockDef { id, name: format!("Block {id}"), shapes: Vec::new(), attrs: Vec::new() };
        for (_, shape, _) in &picked {
            let mut s = shape.clone();
            s.translate(-base.extend(0.0));
            match (&s, attribute_of(match &s {
                Shape::Text { text, .. } => text,
                _ => "",
            })) {
                (Shape::Text { pos, height, .. }, Some((tag, default))) => def.attrs.push(AttrDef { tag, default, pos: *pos, height: *height }),
                _ => def.shapes.push(s),
            }
        }
        let insert = def.insert(base, 1.0, 0.0);
        let gone: Vec<EntityId> = picked.iter().map(|p| p.0).collect();
        let constraints: BTreeSet<ConstraintId> = gone.iter().flat_map(|id| self.doc.constraints_of(*id)).collect();
        let mut cmds: Vec<Command> = vec![Command::AddBlock(def)];
        cmds.extend(constraints.into_iter().map(Command::RemoveConstraint));
        cmds.extend(gone.iter().map(|id| Command::Remove(*id)));
        let e = self.new_entity(insert, layer);
        let new = e.id;
        cmds.push(Command::Add(e));
        self.exec(cmds);
        if self.doc.get(new).is_some() {
            self.set_selection([new]);
            self.block_choice = Some(id);
            self.status = format!("Created Block {id} from {} entities", gone.len());
        }
    }

    /// Places the chosen block at `at` with the Insert block tool's scale.
    pub fn insert_block(&mut self, at: DVec2) {
        let Some(def) = self.block_choice.and_then(|id| self.doc.block(id)) else {
            self.status = "Insert block: make a block first (Create block)".into();
            return;
        };
        let shape = def.insert(at, self.block_scale, 0.0);
        self.add_shape(shape);
    }

    /// Renames a block (its inserts keep pointing at it by id).
    pub fn rename_block(&mut self, id: cad_document::BlockId, name: String) {
        let Some(def) = self.doc.block(id) else { return };
        self.exec(vec![Command::SetBlock(BlockDef { name, ..def.clone() })]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attribute_texts() {
        assert_eq!(attribute_of("{size}"), Some(("SIZE".into(), String::new())));
        assert_eq!(attribute_of(" {PART=Bolt M8} "), Some(("PART".into(), "Bolt M8".into())));
        assert_eq!(attribute_of("{two words}"), None);
        assert_eq!(attribute_of("plain"), None);
        assert_eq!(attribute_of("{}"), None);
    }
}
