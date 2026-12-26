// Generated from the card store by `just card header`: notes go below the end marker.
//! Jarl of the Forsaken {3}{B}
//! Creature — Zombie Cleric, 3/2
//!
//! Flash
//! When this creature enters, destroy target creature or planeswalker an opponent controls that was
//! dealt damage this turn.
//! Foretell {1}{B} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JarlOfTheForsaken
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::PLANESWALKER),
                    ]),
                    Filter::Whose(&Players::EachOpponent),
                    Filter::DealtDamageThisTurn,
                ]),
            ))
            .effect(&destroy(target())),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{1}{B}"))])
    .card();
