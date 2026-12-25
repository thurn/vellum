// Generated from the card store by `just card header`: notes go below the end marker.
//! Arbaaz Mir {R}{W}
//! Legendary Creature — Human Assassin, 2/2
//!
//! Whenever Arbaaz Mir or another nontoken historic permanent you control enters, Arbaaz Mir deals
//! 1 damage to each opponent and you gain 1 life. (Artifacts, legendaries, and Sagas are historic.)
// End of the generated card header.
// Provisional (unread 0d0682959c86, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
        Filter::Historic,
    ])),
);

pub static CARD: CardDef = Printed::ArbaazMir
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .joined(&[vellum_card::Join::And])
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
            gain_life(you(), 1),
        ]))])
    .card();
