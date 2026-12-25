// Generated from the card store by `just card header`: notes go below the end marker.
//! Elderfang Venom {2}{B}{G}
//! Enchantment
//!
//! Attacking Elves you control have deathtouch.
//! Whenever an Elf you control dies, each opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (unread c3cdccf57345, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Elf),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ElderfangVenom
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Attacking,
                Filter::Subtype(Subtype::Elf),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
        }),
        Ability::triggered(&TRIGGER_0)
            .joined(&[vellum_card::Join::And])
            .effect(&sequence(&[
                lose_life(each_opponent(), 1),
                gain_life(you(), 1),
            ])),
    ])
    .card();
