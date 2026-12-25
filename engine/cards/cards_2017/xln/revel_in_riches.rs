// Generated from the card store by `just card header`: notes go below the end marker.
//! Revel in Riches {4}{B}
//! Enchantment
//!
//! Whenever a creature an opponent controls dies, create a Treasure token. (It's an artifact with
//! "{T}, Sacrifice this token: Add one mana of any color.")
//! At the beginning of your upkeep, if you control ten or more Treasures, you win the game.
// End of the generated card header.
// Provisional (unread ab3d126b1334, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::RevelInRiches
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Treasure),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(10),
            ))
            .effect(&win_game(you())),
    ])
    .card()
    .creating(&[&TREASURE]);
