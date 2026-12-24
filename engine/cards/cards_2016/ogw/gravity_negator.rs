// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravity Negator {3}{U}
//! Creature — Eldrazi Drone, 2/3
//!
//! Devoid (This card has no color.)
//! Flying
//! Whenever this creature attacks, you may pay {C}. If you do, another target creature gains flying
//! until end of turn. ({C} represents colorless mana.)
// End of the generated card header.
// Provisional (unread a1620cdcd464, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GravityNegator
    .keywords(Keywords::DEVOID.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
        .effect(&sequence(&[
            may_pay(you(), mana("{C}")),
            if_then(
                if_you_do(),
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::FLYING)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .card();
