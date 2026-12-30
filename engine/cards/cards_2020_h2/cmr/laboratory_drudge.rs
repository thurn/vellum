// Generated from the card store by `just card header`: notes go below the end marker.
//! Laboratory Drudge {3}{U}
//! Creature — Zombie Horror, 3/4
//!
//! At the beginning of each end step, draw a card if you've cast a spell from a graveyard or
//! activated an ability of a card in a graveyard this turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LaboratoryDrudge
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).effect(&if_then(
            Condition::Any(&[
                Condition::Compare(
                    Amount::Tally(
                        Players::You,
                        Tally::SpellsCastMatching(&Filter::CastFrom(Zone::Graveyard)),
                        Span::ThisTurn,
                    ),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                Condition::Compare(
                    Amount::Tally(Players::You, Tally::GraveyardActivations, Span::ThisTurn),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
            ]),
            &draw(you(), 1),
        )),
    ])
    .card();
