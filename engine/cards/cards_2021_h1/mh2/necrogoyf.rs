// Generated from the card store by `just card header`: notes go below the end marker.
//! Necrogoyf {3}{B}{B}
//! Creature — Lhurgoyf, */4
//!
//! Necrogoyf's power is equal to the number of creature cards in all graveyards.
//! At the beginning of each player's upkeep, that player discards a card.
//! Madness {1}{B}{B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Necrogoyf
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::EachPlayer,
                Filter::Types(Types::CREATURE),
            )))],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&discard(that_player(), 1)),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{1}{B}{B}"))])
    .card();
