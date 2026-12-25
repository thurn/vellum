// Generated from the card store by `just card header`: notes go below the end marker.
//! Brawl {3}{R}{R}
//! Instant
//!
//! Until end of turn, all creatures gain "{T}: This creature deals damage equal to its power to
//! target creature."
// End of the generated card header.
// Provisional (unread 93cf963dfba0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Brawl
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::Types(Types::CREATURE)),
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
