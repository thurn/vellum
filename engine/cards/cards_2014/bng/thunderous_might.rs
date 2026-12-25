// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderous Might {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature attacks, it gets +X/+0 until end of turn, where X is your devotion
//! to red. (Each {R} in the mana costs of permanents you control counts toward your devotion to
//! red.)
// End of the generated card header.
// Provisional (unread d42d7f8fbafd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderousMight
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .where_x()
        .effect(&modify(
            that_card(),
            &[Modification::plus_pt_by(
                &Amount::Devotion {
                    players: Players::You,
                    colors: Colors::RED,
                },
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();
