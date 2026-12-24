// Generated from the card store by `just card header`: notes go below the end marker.
//! Harvester of Misery {3}{B}{B}
//! Creature — Spirit, 5/4
//!
//! Menace
//! When this creature enters, other creatures get -2/-2 until end of turn.
//! {1}{B}, Discard this card: Target creature gets -2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread 286d898e63e9, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarvesterOfMisery
    .keywords(Keywords::MENACE)
    .abilities(&[
        when_enters(&modify(
            Objects::Other(&permanents(Filter::Types(Types::CREATURE))),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::DISCARD]))
            .in_hand()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
