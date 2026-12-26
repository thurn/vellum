// Generated from the card store by `just card header`: notes go below the end marker.
//! Campaign of Vengeance {3}{W}{B}
//! Enchantment
//!
//! Whenever a creature you control attacks, defending player loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (unread 89edce220fe3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CampaignOfVengeance
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&sequence(&[
        lose_life(defending_player(), 1),
        gain_life(you(), 1),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
