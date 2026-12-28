// Generated from the card store by `just card header`: notes go below the end marker.
//! Conquest Mission {2}{W}
//! Enchantment
//!
//! Whenever a nontoken artifact you control enters, put a quest counter on this enchantment. Create
//! a 1/1 colorless Borg artifact creature token. If this enchantment has six or more quest counters
//! on it, create two of those tokens instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BORG: CardDef = Token::BorgToken.card();
pub static CARD: CardDef = Printed::ConquestMission
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            nontoken(),
            yours(),
        ])),
    ))
    .effect(&sequence(&[
        add_counters(this(), CounterKind::Quest, 1),
        if_else(
            Condition::Compare(
                Amount::Counters(this(), CounterKind::Quest),
                Comparison::AtLeast,
                Amount::Fixed(6),
            ),
            &create_tokens(you(), &BORG, 2),
            &create_tokens(you(), &BORG, 1),
        ),
    ]))])
    .card()
    .creating(&[&BORG]);
