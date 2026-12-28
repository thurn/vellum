// Generated from the card store by `just card header`: notes go below the end marker.
//! Indelicate Healer {2}{W}
//! Creature — Klingon Warrior Doctor, 3/3
//!
//! Whenever this creature or another Klingon or Warrior you control enters, creatures you control
//! gain lifelink until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const KLINGON_OR_WARRIOR_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Klingon),
            Filter::Subtype(Subtype::Warrior),
        ]),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::IndelicateHealer
    .abilities(&[
        Ability::triggered(&KLINGON_OR_WARRIOR_ENTERS).effect(&modify(
            permanents(creature_you_control()),
            &[Modification::AddKeywords(Keywords::LIFELINK)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
