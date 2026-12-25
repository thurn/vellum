// Generated from the card store by `just card header`: notes go below the end marker.
//! Gruesome Slaughter {6}
//! Sorcery
//!
//! Until end of turn, colorless creatures you control gain "{T}: This creature deals damage equal
//! to its power to target creature."
// End of the generated card header.
// Provisional (unread 07aaf9c11428, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GruesomeSlaughter
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Colorless,
        ])),
        &[Modification::grant(0)],
        Duration::EndOfTurn,
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Power(Objects::This),
        })])
    .card();
