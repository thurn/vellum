// Generated from the card store by `just card header`: notes go below the end marker.
//! Disrupt {U}
//! Instant
//!
//! Counter target instant or sorcery spell unless its controller pays {1}.
//! Draw a card.
// End of the generated card header.
// Phase draft 2ade32310cc8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Disrupt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
        ))
        .effect(&sequence(&[
            unless_its_controller_pays(&counter(target()), mana("{1}")),
            draw(you(), 1),
        ]))])
    .card();
