// Generated from the card store by `just card header`: notes go below the end marker.
//! Halimar Excavator {1}{U}
//! Creature — Human Wizard Ally, 1/3
//!
//! Whenever this creature or another Ally you control enters, target player mills X cards, where X
//! is the number of Allies you control.
// End of the generated card header.
// Provisional (unread 3c3dd19a9a0e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::HalimarExcavator
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .where_x()
        .target(&TargetSpec::player())
        .effect(&Effect::Mill {
            player: target_player(),
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Ally),
                Filter::Whose(&Players::You),
            ]))),
        })])
    .card();
