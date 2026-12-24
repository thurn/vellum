// Generated from the card store by `just card header`: notes go below the end marker.
//! Doomwake Giant {4}{B}
//! Enchantment Creature — Giant, 4/6
//!
//! Constellation — Whenever this creature or another enchantment you control enters, creatures your
//! opponents control get -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 2cee69ed9dac, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::DoomwakeGiant
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ])),
        &[Modification::ModifyPt(-1, -1)],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Constellation")])
    .card();
