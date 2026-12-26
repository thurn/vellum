// Generated from the card store by `just card header`: notes go below the end marker.
//! Koth, the Geomancer {2}{R}
//! Legendary Creature — Human Warrior, 3/2
//!
//! Reach
//! Landfall — Whenever a land you control enters, Koth deals 1 damage to each opponent. If that
//! land is a Mountain, add {R}.
// End of the generated card header.
// Provisional (unread 8000df31f6b6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::KothTheGeomancer
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
            if_then(
                Condition::Is(Objects::TriggeredOn, Filter::Subtype(Subtype::Mountain)),
                &add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(1)),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Land))])])
    .card();
