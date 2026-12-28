// Generated from the card store by `just card header`: notes go below the end marker.
//! Erhnam Djinn {3}{G}
//! Creature — Djinn, 4/5
//!
//! At the beginning of your upkeep, target non-Wall creature an opponent controls gains forestwalk
//! until your next upkeep. (It can't be blocked as long as defending player controls a Forest.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ErhnamDjinn
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Wall)),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FORESTWALK)],
                Duration::UntilYourNextUpkeep,
            )),
    ])
    .card();
