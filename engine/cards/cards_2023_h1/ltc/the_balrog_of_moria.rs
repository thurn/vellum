// Generated from the card store by `just card header`: notes go below the end marker.
//! The Balrog of Moria {4}{B}{B}{R}
//! Legendary Creature — Avatar Demon, 8/8
//!
//! Trample, haste
//! When The Balrog of Moria dies, you may exile it. When you do, for each opponent, exile up to one
//! target creature that player controls.
//! Cycling {3}{R} ({3}{R}, Discard this card: Draw a card.)
//! When you cycle this card, create two Treasure tokens.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::TheBalrogOfMoria
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            may(you(), &exile(Objects::TriggeredOnIn(Zone::Graveyard))),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(
                &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .for_each_opponent(),
            )
            .effect(&exile(target())),
        Ability::cycling(mana("{3}{R}")),
        Ability::when_cycled(&create_tokens(you(), &TREASURE, 2)),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
