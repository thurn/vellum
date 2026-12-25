// Generated from the card store by `just card header`: notes go below the end marker.
//! Tegwyll, Duke of Splendor {1}{U}{B}
//! Legendary Creature — Faerie Noble, 2/3
//!
//! Flying, deathtouch
//! Other Faeries you control get +1/+1.
//! Whenever another Faerie you control dies, you draw a card and you lose 1 life.
// End of the generated card header.
// Provisional (unread bdcc0f98e071, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Faerie),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TegwyllDukeOfSplendor
    .keywords(Keywords::DEATHTOUCH.union(Keywords::FLYING))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Faerie),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&TRIGGER_0)
            .says_you()
            .joined(&[vellum_card::Join::And])
            .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .card();
