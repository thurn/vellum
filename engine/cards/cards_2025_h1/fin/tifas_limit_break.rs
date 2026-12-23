// Generated from the card store by `just card header`: notes go below the end marker.
//! Tifa's Limit Break {G}
//! Instant
//!
//! Tiered (Choose one additional cost.)
//! • Somersault — {0} — Target creature gets +2/+2 until end of turn.
//! • Meteor Strikes — {2} — Double target creature's power and toughness until end of turn.
//! • Final Heaven — {6}{G} — Triple target creature's power and toughness until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE: &[TargetSpec] = &[TargetSpec::creature()];

const fn until_end_of_turn(modifications: &'static [Modification]) -> Effect {
    modify(target(), modifications, Duration::EndOfTurn)
}

const fn times(factor: u8) -> Modification {
    Modification::MultiplyPt {
        factor,
        power: true,
        toughness: true,
    }
}

pub static CARD: CardDef = Printed::TifasLimitBreak
    .abilities(&[Ability::modal(&Modal::tiered(&[
        Mode::new(
            &until_end_of_turn(&[Modification::ModifyPt(2, 2)]),
            CREATURE,
        )
        .costed(ManaCost::NONE, Some("Somersault")),
        Mode::new(&until_end_of_turn(&[times(2)]), CREATURE)
            .costed(mana("{2}"), Some("Meteor Strikes")),
        Mode::new(&until_end_of_turn(&[times(3)]), CREATURE)
            .costed(mana("{6}{G}"), Some("Final Heaven")),
    ]))])
    .card();
