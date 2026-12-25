// Generated from the card store by `just card header`: notes go below the end marker.
//! Loot, the Key to Everything {G}{U}{R}
//! Legendary Creature — Beast Noble, 1/2
//!
//! Ward {1}
//! At the beginning of your upkeep, exile the top X cards of your library, where X is the number of
//! card types among other nonland permanents you control. You may play those cards this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of card types among other nonland permanents you control."
const TYPES_AMONG_OTHERS: Amount = Amount::Distinct(
    Quality::CardType,
    &permanents(Filter::All(&[
        nonland(),
        yours(),
        Filter::Not(&Filter::OneOf(&Objects::This)),
    ])),
);

pub static CARD: CardDef = Printed::LootTheKeyToEverything
    .abilities(&[
        Ability::ward(Cost::mana(mana("{1}"))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            exile(top_of_library_amount(&Players::You, &TYPES_AMONG_OTHERS)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .card();
