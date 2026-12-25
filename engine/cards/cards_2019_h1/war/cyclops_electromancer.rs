// Generated from the card store by `just card header`: notes go below the end marker.
//! Cyclops Electromancer {4}{R}
//! Creature — Cyclops Wizard, 4/2
//!
//! When this creature enters, it deals X damage to target creature an opponent controls, where X is
//! the number of instant and sorcery cards in your graveyard.
// End of the generated card header.
// Provisional (unread a159d9eb8806, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CyclopsElectromancer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            )),
        })])
    .card();
