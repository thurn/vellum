// Generated from the card store by `just card header`: notes go below the end marker.
//! Arni, Humble Scribe {2}{U}
//! Legendary Creature — Human Wizard, 3/2
//!
//! Whenever another nontoken creature you control enters, untap Arni.
//! {T}: Draw a card, then discard a card.
// End of the generated card header.
// Provisional (unread cdb55c2b9596, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ArniHumbleScribe
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&Effect::Untap(this())),
        Ability::activated(Cost::TAP).effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
