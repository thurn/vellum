// Generated from the card store by `just card header`: notes go below the end marker.
//! Avatar of Might {6}{G}{G}
//! Creature — Avatar, 8/8
//!
//! If an opponent controls at least four more creatures than you, this spell costs {6} less to
//! cast.
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CREATURES: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::AvatarOfMight
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::Less(6),
    ))
    .on_the_stack()
    .only_if(&Condition::Compare(
        Amount::Most(Players::EachOpponent, &CREATURES),
        Comparison::AtLeast,
        Amount::Plus(4, &CREATURES),
    ))])
    .card();
