// Generated from the card store by `just card header`: notes go below the end marker.
//! Cactusfolk Sureshot {2}{R}{G}
//! Creature — Plant Mercenary, 4/4
//!
//! Reach
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! At the beginning of combat on your turn, other creatures you control with power 4 or greater
//! gain trample and haste until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CactusfolkSureshot
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &modify(
                Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    power_at_least(4),
                ]))),
                &[Modification::AddKeywords(
                    Keywords::TRAMPLE.union(Keywords::HASTE),
                )],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();
