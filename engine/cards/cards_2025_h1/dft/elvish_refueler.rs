// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Refueler {2}{G}
//! Creature — Elf Druid, 2/3
//!
//! During your turn, as long as you haven't activated an exhaust ability this turn, you may
//! activate exhaust abilities as though they haven't been activated.
//! Exhaust — {1}{G}: Put a +1/+1 counter on this creature. (Activate each exhaust ability only
//! once.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishRefueler
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::ACTIVATE_EXHAUST_AGAIN),
            when: When::AsUsual,
        })
        .only_if(&Condition::All(&[
            Condition::TurnOf(Players::You),
            Condition::Compare(
                Amount::Tally(Players::You, Tally::ExhaustActivations, Span::ThisTurn),
                Comparison::AtMost,
                Amount::Fixed(0),
            ),
        ])),
        Ability::activated(Cost::mana(mana("{1}{G}")))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1))
            .exhaust(),
    ])
    .card();
