// Generated from the card store by `just card header`: notes go below the end marker.
//! Gatekeeper of Malakir {B}{B}
//! Creature — Vampire Warrior, 2/2
//!
//! Kicker {B} (You may pay an additional {B} as you cast this spell.)
//! When this creature enters, if it was kicked, target player sacrifices a creature of their
//! choice.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GatekeeperOfMalakir
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::player())
        .effect(&sacrifice_chosen(
            target_player(),
            Filter::Types(Types::CREATURE),
            1,
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
