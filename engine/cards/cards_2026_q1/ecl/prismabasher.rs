// Generated from the card store by `just card header`: notes go below the end marker.
//! Prismabasher {4}{G}{G}
//! Creature — Elemental, 6/6
//!
//! Trample
//! Vivid — When this creature enters, up to X target creatures you control get +X/+X until end of
//! turn, where X is the number of colors among permanents you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of colors among permanents you control": it limits the targets as they are chosen,
/// and is counted again as the ability resolves.
static COLORS: Amount = Amount::Distinct(Quality::Color, &permanents(yours()));

pub static CARD: CardDef = Printed::Prismabasher
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&modify(
        target(),
        &[Modification::plus_pt_by(&COLORS, &COLORS)],
        Duration::EndOfTurn,
    ))
    .target(&TargetSpec::up_to_amount(
        &COLORS,
        TargetKind::Permanent,
        creature_you_control(),
    ))])
    .flavor_words(&[FlavorWord::new(0, "Vivid")])
    .card();
