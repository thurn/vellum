//! What the dump says of each target a spell or ability asks for.

use serde::Serialize;

/// One instance of the word "target".
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is a separate word of Oracle text: up to, X, other, another of the targets"
)]
#[derive(Debug, Serialize)]
pub struct TargetFacts {
    /// What it may choose: Permanent, Spell, `SpellOrPermanent`, `GraveyardCard` or Player.
    pub kind: String,
    pub count: u8,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub optional: bool,
    /// The X announced is the most targets, or exactly how many, in place of `count`.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub count_x: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub other: bool,
    /// "Another target" among a spell's targets: never what an earlier target of the same
    /// ability or mode chose.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub distinct: bool,
}
