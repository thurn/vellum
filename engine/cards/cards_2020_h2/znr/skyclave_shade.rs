// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyclave Shade {1}{B}
//! Creature — Shade, 3/1
//!
//! Kicker {2}{B}
//! This creature can't block.
//! If this creature was kicked, it enters with two +1/+1 counters on it.
//! Landfall — Whenever a land you control enters, if this card is in your graveyard and it's your
//! turn, you may cast it from your graveyard this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::SkyclaveShade
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
        ))
        .only_if(&Condition::Paid(CastingKind::Kicker)),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::A(Filter::All(&[land(), yours()])),
        ))
        .landfall()
        .in_graveyard()
        .only_if(&Condition::TurnOf(Players::You))
        .effect(&permit_cast(
            you(),
            this(),
            Duration::EndOfTurn,
            CastTerms::PLAIN.worded_this_turn(),
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
