// Generated from the card store by `just card header`: notes go below the end marker.
//! Dusk Feaster {5}{B}{B}
//! Creature — Vampire, 4/5
//!
//! Delirium — This spell costs {2} less to cast if there are four or more card types among cards in
//! your graveyard.
//! Flying
// End of the generated card header.
// Provisional (unread 7d860936b575, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuskFeaster
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Any,
        SpellCost::Less(2),
    ))
    .on_the_stack()
    .only_if(&Condition::Compare(
        Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
        Comparison::AtLeast,
        Amount::Fixed(4),
    ))])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();
