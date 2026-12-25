// Generated from the card store by `just card header`: notes go below the end marker.
//! Gempalm Polluter {5}{B}
//! Creature — Zombie, 4/3
//!
//! Cycling {B}{B} ({B}{B}, Discard this card: Draw a card.)
//! When you cycle this card, you may have target player lose life equal to the number of Zombies on
//! the battlefield.
// End of the generated card header.
// Provisional (unread 6bbe21dcf849, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GempalmPolluter
    .abilities(&[
        Ability::cycling(mana("{B}{B}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::player())
            .effect(&may(
                you(),
                &Effect::LoseLife {
                    player: target_player(),
                    amount: Amount::Count(&permanents(Filter::Subtype(Subtype::Zombie))),
                },
            )),
    ])
    .card();
