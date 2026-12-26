// Generated from the card store by `just card header`: notes go below the end marker.
//! The Celestus {3}
//! Legendary Artifact
//!
//! If it's neither day nor night, it becomes day as The Celestus enters.
//! {T}: Add one mana of any color.
//! {3}, {T}: If it's night, it becomes day. Otherwise, it becomes night. Activate only as a
//! sorcery.
//! Whenever day becomes night or night becomes day, you gain 1 life. You may draw a card. If you
//! do, discard a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheCelestus
    .abilities(&[
        Ability::replacing(&Replacement::BECOMES_DAY_AS_ENTERS),
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .effect(&if_else(
                Condition::ItIs(TimeOfDay::Night),
                &Effect::ItBecomes(TimeOfDay::Day),
                &Effect::ItBecomes(TimeOfDay::Night),
            )),
        Ability::triggered(&Trigger::DAY_NIGHT_CHANGES).effect(&sequence(&[
            gain_life(you(), 1),
            may(you(), &draw(you(), 1)),
            if_then(Condition::Did, &discard(you(), 1)),
        ])),
    ])
    .card();
