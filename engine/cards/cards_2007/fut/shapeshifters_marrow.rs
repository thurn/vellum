// Generated from the card store by `just card header`: notes go below the end marker.
//! Shapeshifter's Marrow {2}{U}{U}
//! Enchantment
//!
//! At the beginning of each opponent's upkeep, that player reveals the top card of their library.
//! If it's a creature card, the player puts the card into their graveyard and this enchantment
//! becomes a copy of that card. (If it does, it loses this ability.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShapeshiftersMarrow
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachOpponent)).effect(
            &sequence(&[
                reveal(top_of_library(&that_player(), 1)),
                if_then(
                    Condition::Is(those(), Filter::Types(Types::CREATURE)),
                    &sequence(&[
                        put_into_graveyard(those()),
                        become_copy(this(), those(), Duration::Indefinite),
                    ]),
                ),
            ]),
        ),
    ])
    .card();
