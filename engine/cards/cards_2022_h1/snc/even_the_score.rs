// Generated from the card store by `just card header`: notes go below the end marker.
//! Even the Score {X}{U}{U}{U}
//! Instant
//!
//! This spell costs {U}{U}{U} less to cast if an opponent has drawn four or more cards this turn.
//! Draw X cards.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EvenTheScore
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessMana(&mana("{U}{U}{U}")),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Most(
                Players::EachOpponent,
                &Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
            ),
            Comparison::AtLeast,
            Amount::Fixed(4),
        )),
        Ability::spell().effect(&Effect::Draw {
            player: you(),
            count: Amount::X,
        }),
    ])
    .card();
