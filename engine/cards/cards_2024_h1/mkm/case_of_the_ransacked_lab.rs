// Generated from the card store by `just card header`: notes go below the end marker.
//! Case of the Ransacked Lab {2}{U}
//! Enchantment — Case
//!
//! Instant and sorcery spells you cast cost {1} less to cast.
//! To solve — You've cast four or more instant and sorcery spells this turn. (If unsolved, solve at
//! the beginning of your end step.)
//! Solved — Whenever you cast an instant or sorcery spell, draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaseOfTheRansackedLab
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            instant_or_sorcery(),
            SpellCost::Less(1),
        )),
        Ability::to_solve(&Condition::Compare(
            Amount::Tally(
                Players::You,
                Tally::InstantsAndSorceriesCast,
                Span::ThisTurn,
            ),
            Comparison::AtLeast,
            Amount::Fixed(4),
        )),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .solved()
            .effect(&draw(you(), 1)),
    ])
    .card();
