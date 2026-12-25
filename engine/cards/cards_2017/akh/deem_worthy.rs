// Generated from the card store by `just card header`: notes go below the end marker.
//! Deem Worthy {4}{R}
//! Instant
//!
//! Deem Worthy deals 7 damage to target creature.
//! Cycling {3}{R} ({3}{R}, Discard this card: Draw a card.)
//! When you cycle this card, you may have it deal 2 damage to target creature.
// End of the generated card header.
// Provisional (unread 7a23d4f04748, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeemWorthy
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(7),
            }),
        Ability::cycling(mana("{3}{R}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(2),
                },
            )),
    ])
    .card();
