// Generated from the card store by `just card header`: notes go below the end marker.
//! Riptide Chimera {2}{U}
//! Enchantment Creature — Chimera, 3/4
//!
//! Flying
//! At the beginning of your upkeep, return an enchantment you control to its owner's hand.
// End of the generated card header.
// Provisional (unread 33dc47c27e71, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiptideChimera
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            choose(
                you(),
                cards_in(Zone::Battlefield, &you(), Filter::Types(Types::ENCHANTMENT)),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
