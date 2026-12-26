// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Trance {2}{U}{U}
//! Instant
//!
//! Until end of turn, Wizards you control gain "{T}: Counter target spell."
// End of the generated card header.
// Provisional (unread 670cfdfa0732, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsychicTrance
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Wizard),
        ])),
        &[Modification::grant(0)],
        Duration::EndOfTurn,
    ))])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::spell())
        .effect(&counter(target()))])
    .card();
