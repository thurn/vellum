// Generated from the card store by `just card header`: notes go below the end marker.
//! Rupture {2}{R}
//! Sorcery
//!
//! Sacrifice a creature. Rupture deals damage equal to that creature's power to each creature
//! without flying and each player.
// End of the generated card header.
// Provisional (unread d8ee7262633a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rupture
    .abilities(&[Ability::spell().effect(&sequence(&[
        sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1),
        Effect::DealDamage {
            to: Recipients::Both(
                each_player(),
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                ])),
            ),
            amount: Amount::Power(Objects::Sacrificed),
        },
    ]))])
    .card();
