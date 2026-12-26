// Generated from the card store by `just card header`: notes go below the end marker.
//! Arclight Phoenix {3}{R}
//! Creature — Phoenix, 3/2
//!
//! Flying, haste
//! At the beginning of combat on your turn, if you've cast three or more instant and sorcery spells
//! this turn, return this card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArclightPhoenix
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .in_graveyard()
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::You,
                    Tally::SpellsCastMatching(&Filter::AnyOf(&[
                        Filter::Types(Types::INSTANT),
                        Filter::Types(Types::SORCERY),
                    ])),
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&return_to_battlefield(this())),
    ])
    .card();

