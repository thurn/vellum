// Generated from the card store by `just card header`: notes go below the end marker.
//! Recycle {4}{G}{G}
//! Enchantment
//!
//! Skip your draw step.
//! Whenever you play a card, draw a card.
//! Your maximum hand size is two.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PLAYS_A_CARD: Trigger = Trigger::plays_card(Players::You, ZoneSet::ALL, Filter::Any);

pub static CARD: CardDef = Printed::Recycle
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::TakeStep(TurnStep::Draw),
            when: When::Never,
        }),
        Ability::triggered(&PLAYS_A_CARD).effect(&draw(you(), 1)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MaximumHandSize(HandSize::Set(2)),
            when: When::AsUsual,
        }),
    ])
    .card();
