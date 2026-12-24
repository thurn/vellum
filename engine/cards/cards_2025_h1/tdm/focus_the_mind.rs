// Generated from the card store by `just card header`: notes go below the end marker.
//! Focus the Mind {4}{U}
//! Instant
//!
//! This spell costs {2} less to cast if you've cast another spell this turn.
//! Draw three cards, then discard a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You've cast another spell this turn": this one isn't counted yet when its cost is set.
const ANOTHER_SPELL: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::FocusTheMind
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&ANOTHER_SPELL),
        Ability::spell().effect(&sequence(&[draw(you(), 3), discard(you(), 1)])),
    ])
    .card();
