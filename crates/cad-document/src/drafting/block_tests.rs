use super::*;
use crate::{DocError, Entity};
use std::f64::consts::FRAC_PI_2;

fn def() -> BlockDef {
    BlockDef {
        id: 1,
        name: "bolt".into(),
        shapes: vec![Shape::Line { a: DVec2::ZERO, b: DVec2::new(10.0, 0.0) }],
        attrs: vec![AttrDef { tag: "SIZE".into(), default: "M8".into(), pos: DVec2::new(0.0, 2.0), height: 1.0 }],
    }
}

fn insert_entity(id: u64, shape: Shape) -> Entity {
    Entity { id, name: format!("Insert {id}"), shape, layer: 0, sketch: 0, construction: false, group: None, meta: Default::default(), order: 0, width: 0.0 }
}

#[test]
fn placing_turns_scales_and_fills_attributes() {
    let d = def();
    let Shape::Insert { shapes, attrs, .. } = d.insert(DVec2::new(5.0, 5.0), 2.0, FRAC_PI_2) else { panic!() };
    assert_eq!(attrs, vec![("SIZE".to_string(), "M8".to_string())]);
    let Shape::Line { a, b } = shapes[0] else { panic!("{:?}", shapes[0]) };
    assert!(a.distance(DVec2::new(5.0, 5.0)) < 1e-9 && b.distance(DVec2::new(5.0, 25.0)) < 1e-9, "{a} {b}");
    let Shape::Text { pos, height, text, .. } = &shapes[1] else { panic!() };
    assert!(pos.distance(DVec2::new(1.0, 5.0)) < 1e-9 && *height == 2.0 && text == "M8", "{pos}");
    // An empty value shows nothing.
    assert_eq!(d.placed(DVec2::ZERO, 1.0, 0.0, &[("SIZE".into(), String::new())]).len(), 1);
}

#[test]
fn definitions_are_checked_kept_while_used_and_refresh_inserts() {
    let mut doc = Document::new("b");
    assert!(matches!(doc.apply(Command::Add(insert_entity(1, def().insert(DVec2::ZERO, 1.0, 0.0)))), Err(DocError::BlockNotFound(1))));
    assert_eq!(doc.apply(Command::AddBlock(def())).unwrap(), Command::RemoveBlock(1));
    assert!(matches!(doc.apply(Command::AddBlock(BlockDef { id: 2, ..def() })), Err(DocError::BadBlock(_))), "same name");
    let nested = BlockDef { id: 3, name: "n".into(), shapes: vec![def().insert(DVec2::ZERO, 1.0, 0.0)], attrs: Vec::new() };
    assert!(matches!(doc.apply(Command::AddBlock(nested)), Err(DocError::BadBlock(_))));
    doc.apply(Command::Add(insert_entity(1, def().insert(DVec2::new(1.0, 0.0), 1.0, 0.0)))).unwrap();
    assert!(matches!(doc.apply(Command::RemoveBlock(1)), Err(DocError::BlockInUse(1))));
    assert_eq!(doc.next_block_id(), 2);
    // A longer line in the definition reaches the insert through refresh_inserts.
    let longer = BlockDef { shapes: vec![Shape::Line { a: DVec2::ZERO, b: DVec2::new(20.0, 0.0) }], ..def() };
    let cmds = doc.refresh_inserts(&longer);
    assert_eq!(cmds.len(), 1);
    doc.apply(Command::SetBlock(longer)).unwrap();
    for c in cmds {
        doc.apply(c).unwrap();
    }
    let Shape::Insert { shapes, .. } = &doc.get(1).unwrap().shape else { panic!() };
    assert_eq!(shapes[0], Shape::Line { a: DVec2::new(1.0, 0.0), b: DVec2::new(21.0, 0.0) });
}
