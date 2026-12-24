// Generated from the card store by `just card header`: notes go below the end marker.
//! Melancholic Poet {1}{B}
//! Creature — Elf Bard, 2/2
//!
//! Repartee — Whenever you cast an instant or sorcery spell that targets a creature, each opponent
//! loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (unread 4f5154796577, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::All(&[
            instant_or_sorcery(),
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::CREATURE),
                }),
                only: false,
            },
        ])
    },
);

pub static CARD: CardDef = Printed::MelancholicPoet
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .joined(&[vellum_card::Join::And])
        .effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Repartee")])
    .card();
