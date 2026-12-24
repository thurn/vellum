// Generated from the card store by `just card header`: notes go below the end marker.
//! Smaug the Magnificent {2}{R}{R}
//! Legendary Creature — Dragon, 4/3
//!
//! Flying, haste
//! Whenever Smaug attacks, he deals damage equal to the number of Treasures you control to any
//! target.
//! At the beginning of your upkeep, create a Treasure token.
// End of the generated card header.
// Provisional (unread a542543fa05f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
use vellum_card::SpecIx;

pub static CARD: CardDef =
    Printed::SmaugTheMagnificent
        .keywords(Keywords::FLYING.union(Keywords::HASTE))
        .abilities(&[
            Ability::triggered(&Trigger::ATTACKS)
                .target(&TargetSpec::any_target())
                .effect(&Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Treasure),
                        Filter::Whose(&Players::You),
                    ]))),
                }),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&create_tokens(you(), &TREASURE, 1)),
        ])
        .card()
        .creating(&[&TREASURE]);
