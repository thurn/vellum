// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulless One {3}{B}
//! Creature — Zombie Avatar, */*
//!
//! Soulless One's power and toughness are each equal to the number of Zombies on the battlefield
//! plus the number of Zombie cards in all graveyards.
// End of the generated card header.
// Provisional (unread e5f04bc4fbf1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoullessOne
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Sum(
                &Amount::Count(&permanents(Filter::Subtype(Subtype::Zombie))),
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::EachPlayer,
                    Filter::Subtype(Subtype::Zombie),
                )),
            ),
            &Amount::Sum(
                &Amount::Count(&permanents(Filter::Subtype(Subtype::Zombie))),
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::EachPlayer,
                    Filter::Subtype(Subtype::Zombie),
                )),
            ),
        )],
    })])
    .card();
