// Generated from the card store by `just card header`: notes go below the end marker.
//! Scour the Laboratory {4}{U}{U}
//! Instant
//!
//! Delirium — This spell costs {2} less to cast if there are four or more card types among cards in
//! your graveyard.
//! Draw three cards.
// End of the generated card header.
// Provisional (unread eae123e6f997, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScourTheLaboratory
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(4),
        )),
        Ability::spell().effect(&draw(you(), 3)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();
