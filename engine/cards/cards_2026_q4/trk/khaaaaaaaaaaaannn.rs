// Generated from the card store by `just card header`: notes go below the end marker.
//! Khaaaaaaaaaaaannn! {X}{R}
//! Instant
//!
//! Khaaaaaaaaaaaannn! deals twice X damage to target creature. If that creature would die this
//! turn, exile it instead.
// End of the generated card header.
// Provisional (unread 3afdbca3efcd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Khaaaaaaaaaaaannn
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Times(2, &Amount::X),
            },
            exile_instead_if_dies_this_turn(target()),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();
