// Generated from the card store by `just card header`: notes go below the end marker.
//! Yellowjacket, Heartless Marauder {1}{B}
//! Legendary Creature — Human Rogue Villain, 1/2
//!
//! Flying
//! Whenever another Villain you control enters, Yellowjacket gets +1/+0 and gains lifelink until
//! end of turn.
// End of the generated card header.
// Provisional (unread 43a0430fe1a6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Villain),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::YellowjacketHeartlessMarauder
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        this(),
        &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::LIFELINK),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
