// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana's Contract {3}{B}{B}
//! Enchantment
//!
//! When this enchantment enters, you draw four cards and you lose 4 life.
//! At the beginning of your upkeep, if you control four or more Demons with different names, you
//! win the game.
// End of the generated card header.
// Provisional (unread f845750f098b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LilianasContract
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 4), lose_life(you(), 4)]))
            .says_you()
            .joined(&[vellum_card::Join::And]),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Distinct(
                    Quality::Name,
                    &permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Demon),
                        Filter::Whose(&Players::You),
                    ])),
                ),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .effect(&win_game(you())),
    ])
    .card();
