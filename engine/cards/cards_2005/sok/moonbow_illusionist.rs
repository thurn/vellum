// Generated from the card store by `just card header`: notes go below the end marker.
//! Moonbow Illusionist {2}{U}
//! Creature — Moonfolk Wizard, 2/1
//!
//! Flying
//! {2}, Return a land you control to its owner's hand: Target land becomes the basic land type of
//! your choice until end of turn.
// End of the generated card header.
// Provisional (unread e23a93abe823, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoonbowIllusionist
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::return_to_hand(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::Types(Types::LAND),
    ))
    .effect(&modify(
        target(),
        &[Modification::Chosen {
            kind: ChosenKind::BasicLandType,
            set: true,
        }],
        Duration::EndOfTurn,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
