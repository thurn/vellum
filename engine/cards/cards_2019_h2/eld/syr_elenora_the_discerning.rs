// Generated from the card store by `just card header`: notes go below the end marker.
//! Syr Elenora, the Discerning {3}{U}{U}
//! Legendary Creature — Human Knight, */4
//!
//! Syr Elenora's power is equal to the number of cards in your hand.
//! When Syr Elenora enters, draw a card.
//! Spells your opponents cast that target Syr Elenora cost {2} more to cast.
// End of the generated card header.
// Provisional (unread 87abf26b10df, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SyrElenoraTheDiscerning
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&hand_of(&Players::You)))],
        }),
        when_enters(&draw(you(), 1)),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachOpponent,
            targets_this(),
            SpellCost::More(2),
        )),
    ])
    .card();
