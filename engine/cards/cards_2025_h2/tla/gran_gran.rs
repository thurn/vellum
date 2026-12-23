// Generated from the card store by `just card header`: notes go below the end marker.
//! Gran-Gran {U}
//! Legendary Creature — Human Peasant Ally, 1/2
//!
//! Whenever Gran-Gran becomes tapped, draw a card, then discard a card.
//! Noncreature spells you cast cost {1} less to cast as long as there are three or more Lesson
//! cards in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GranGran
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED)
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            noncreature(),
            SpellCost::Less(1),
        ))
        .only_if(&Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Subtype(Subtype::Lesson),
            )),
            Comparison::AtLeast,
            Amount::Fixed(3),
        )),
    ])
    .card();
