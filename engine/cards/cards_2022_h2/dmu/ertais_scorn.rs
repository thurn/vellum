// Generated from the card store by `just card header`: notes go below the end marker.
//! Ertai's Scorn {1}{U}{U}
//! Instant
//!
//! This spell costs {U} less to cast if an opponent cast two or more spells this turn.
//! Counter target spell.
// End of the generated card header.
// Provisional (unread d0d33c620069, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ErtaisScorn
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessMana(&mana("{U}")),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Most(
                Players::EachOpponent,
                &Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
            ),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&counter(target())),
    ])
    .card();
