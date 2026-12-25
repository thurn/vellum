// Generated from the card store by `just card header`: notes go below the end marker.
//! Avatar of Will {6}{U}{U}
//! Creature — Avatar, 5/6
//!
//! If an opponent has no cards in hand, this spell costs {6} less to cast.
//! Flying
// End of the generated card header.
// Provisional (unread 81aca097a394, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvatarOfWill
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::Less(6),
    ))
    .on_the_stack()
    .only_if(&Condition::Compare(
        Amount::Fewest(
            Players::EachOpponent,
            &Amount::Count(&hand_of(&Players::You)),
        ),
        Comparison::Equal,
        Amount::Fixed(0),
    ))])
    .card();
