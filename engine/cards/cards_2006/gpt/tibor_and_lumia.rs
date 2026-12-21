// Generated from the card store by `just card header`: notes go below the end marker.
//! Tibor and Lumia {2}{U}{R}
//! Legendary Creature — Human Wizard, 3/3
//!
//! Whenever you cast a blue spell, target creature gains flying until end of turn.
//! Whenever you cast a red spell, Tibor and Lumia deals 1 damage to each creature without flying.
// End of the generated card header.
// Phase draft 85643045a985: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TiborAndLumia
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLUE)))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::RED))).effect(
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                ]))),
                amount: Amount::Fixed(1),
            },
        ),
    ])
    .card();
