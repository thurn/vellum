// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Taskmaster {R}
//! Creature — Goblin, 1/1
//!
//! {1}{R}: Target Goblin creature gets +1/+0 until end of turn.
//! Morph {R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
// End of the generated card header.
// Phase draft 687e0f0ee665: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinTaskmaster
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{R}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Goblin),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{R}")))])
    .card();
