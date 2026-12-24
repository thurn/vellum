// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravity Well {1}{G}{G}
//! Enchantment
//!
//! Whenever a creature with flying attacks, it loses flying until end of turn.
// End of the generated card header.
// Provisional (unread 6230e5532eff, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Keywords(Keywords::FLYING),
    ])),
);

pub static CARD: CardDef = Printed::GravityWell
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        that_card(),
        &[Modification::LoseKeywords(Keywords::FLYING)],
        Duration::EndOfTurn,
    ))])
    .card();
