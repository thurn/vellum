// Generated from the card store by `just card header`: notes go below the end marker.
//! Midnight Entourage {2}{B}{B}
//! Creature — Aetherborn Rogue, 3/3
//!
//! Other Aetherborn you control get +1/+1.
//! Whenever this creature or another Aetherborn you control dies, you draw a card and you lose 1
//! life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Aetherborn),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MidnightEntourage
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Aetherborn),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
    ])
    .wordings(&[Wording::of(1).says_you().joined(&[Join::And])])
    .card();
