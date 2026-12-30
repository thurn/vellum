// Generated from the card store by `just card header`: notes go below the end marker.
//! Ingenious Artillerist {2}{R}
//! Creature — Human Artificer, 3/1
//!
//! Whenever one or more artifacts you control enter, this creature deals that much damage to each
//! opponent.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACTS_ENTER: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
)
.batched();

pub static CARD: CardDef = Printed::IngeniousArtillerist
    .abilities(&[Ability::triggered(&ARTIFACTS_ENTER)
        .effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Count(&Objects::Carried),
        })])
    .card();
