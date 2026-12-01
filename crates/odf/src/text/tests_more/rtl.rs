//! Right-to-left paragraphs (ODF 1.3 §20.404 `style:writing-mode` on paragraph properties: `rl-tb`
//! and `rl`), read as WordCraft's bidirectional paragraphs and written back.

use crate::text::tests::{NS_T, package};
use crate::text::{export, import};
use craft_wordmodel::Document;

fn open(mode: &str) -> Document {
    let content = format!(
        r#"<office:document-content {NS_T}><office:automatic-styles><style:style style:name="P1" style:family="paragraph"><style:paragraph-properties style:writing-mode="{mode}"/></style:style></office:automatic-styles><office:body><office:text><text:p text:style-name="P1">שלום עולם</text:p><text:p>Left to right</text:p></office:text></office:body></office:document-content>"#
    );
    import(&package(&content, None)).unwrap()
}

fn bidi(d: &Document) -> Vec<Option<bool>> {
    d.body.iter().filter_map(|b| b.as_para()).map(|p| p.props.bidi).collect()
}

#[test]
fn right_to_left_paragraphs_are_read() {
    assert_eq!(bidi(&open("rl-tb")), [Some(true), None]);
    assert_eq!(bidi(&open("rl")), [Some(true), None]);
    assert_eq!(bidi(&open("lr-tb")), [None, None]);
}

#[test]
fn right_to_left_paragraphs_round_trip() {
    let d = open("rl-tb");
    assert_eq!(bidi(&import(&export(&d).unwrap()).unwrap()), [Some(true), None]);
}

/// A right-to-left table (Word's `w:bidiVisual`: its first column at the right) is written with
/// its table style's `style:writing-mode="rl-tb"` and read back right to left; a left-to-right one
/// stays as it is.
#[test]
fn right_to_left_tables_round_trip() {
    let mut d = Document::from_text("");
    let mut rtl = craft_wordmodel::Table::new(1, 2, 300.0);
    rtl.props.bidi_visual = true;
    d.body.push(std::sync::Arc::new(craft_wordmodel::Block::Table(rtl)));
    d.body.push(std::sync::Arc::new(craft_wordmodel::Block::Table(craft_wordmodel::Table::new(1, 2, 300.0))));
    let bytes = export(&d).unwrap();
    assert!(crate::text::tests::content_of(&bytes).contains("style:writing-mode=\"rl-tb\""));
    let back = import(&bytes).unwrap();
    let tables: Vec<bool> = back.body.iter().filter_map(|b| b.as_table()).map(|t| t.props.bidi_visual).collect();
    assert_eq!(tables, [true, false]);
}
