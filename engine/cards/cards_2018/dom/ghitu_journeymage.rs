// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghitu Journeymage {2}{R}
//! Creature — Human Wizard, 3/2
//!
//! When this creature enters, if you control another Wizard, this creature deals 2 damage to each
//! opponent.
// End of the generated card header.
// Provisional (unread dbd75d6cae49, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhituJourneymage
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Wizard),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            })),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(2),
        })])
    .card();
