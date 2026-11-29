use super::*;
use cad_params::Dim;

fn cell(content: &str, alias: Option<&str>) -> Option<Cell> {
    Some(Cell { content: content.into(), alias: alias.map(str::to_string) })
}

fn put(d: &mut Document, cells: Vec<(&str, Option<Cell>)>) -> Result<(), String> {
    let cmds = d.set_cells(cells.into_iter().map(|(a, c)| (a.to_string(), c)).collect())?;
    for c in cmds {
        d.apply(c).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[test]
fn addresses() {
    assert_eq!(parse_addr("A1"), Some((0, 1)));
    assert_eq!(parse_addr("Z999"), Some((25, 999)));
    assert_eq!(parse_addr("a1"), None);
    assert_eq!(parse_addr("A0"), None);
    assert_eq!(parse_addr("A01"), None);
    assert_eq!(parse_addr("AA1"), None);
    assert_eq!(addr(1, 12), "B12");
}

#[test]
fn formulas_units_references_text_and_errors() {
    let mut d = Document::new("s");
    put(&mut d, vec![("A1", cell("40 mm", None)), ("A2", cell("=A1 * 2 + 1 cm", None)), ("A3", cell("Bolt M8", None)), ("A4", cell("=A9 + 5", None))]).unwrap();
    let CellValue::Number(v) = d.cell_value("A2") else { panic!("{:?}", d.cell_value("A2")) };
    assert!((v.v - 90.0).abs() < 1e-9 && v.dim == Dim::LENGTH, "{v:?}");
    assert_eq!(d.cell_value("A3"), CellValue::Text("Bolt M8".into()));
    // An empty cell counts as 0.
    assert!(matches!(d.cell_value("A4"), CellValue::Number(v) if (v.v - 5.0).abs() < 1e-12));
    assert_eq!(d.cell_value("B7"), CellValue::Empty);
    put(&mut d, vec![("B1", cell("=B2", None)), ("B2", cell("=B1", None))]).unwrap();
    assert!(matches!(d.cell_value("B1"), CellValue::Error(e) if e.contains("circular")));
}

#[test]
fn aliases_are_parameters_that_follow_the_cells() {
    let mut d = Document::new("s");
    put(&mut d, vec![("A1", cell("40 mm", None)), ("B1", cell("=A1 / 2", Some("half")))]).unwrap();
    assert_eq!(d.params().get("half"), Some("(40 mm) / 2"));
    assert!((d.params().eval_expr("half").unwrap().v - 20.0).abs() < 1e-12);
    // A change to A1 reaches the parameter in the same step.
    put(&mut d, vec![("A1", cell("50 mm", None))]).unwrap();
    assert!((d.params().eval_expr("half").unwrap().v - 25.0).abs() < 1e-12);
    // Dropping the alias drops the parameter; an alias cannot take over a parameter the sheet does not own.
    put(&mut d, vec![("B1", cell("=A1 / 2", None))]).unwrap();
    assert_eq!(d.params().get("half"), None);
    d.apply(Command::SetParam { name: "w".into(), expr: Some("3 mm".into()) }).unwrap();
    assert!(put(&mut d, vec![("C1", cell("1", Some("w")))]).unwrap_err().contains("exists already"));
    assert!(put(&mut d, vec![("C1", cell("1", Some("A2")))]).is_err(), "an address is no alias");
    // Undo of a SetCell restores the old cell.
    let inv = d.apply(Command::SetCell { at: "A1".into(), cell: None }).unwrap();
    assert_eq!(inv, Command::SetCell { at: "A1".into(), cell: cell("50 mm", None) });
}
