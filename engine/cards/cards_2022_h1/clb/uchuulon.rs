// Generated from the card store by `just card header`: notes go below the end marker.
//! Uchuulon {3}{B}
//! Creature — Crab Ooze Horror, */4
//!
//! Uchuulon's power is equal to the number of Crabs, Oozes, and/or Horrors you control.
//! Horrific Symbiosis — At the beginning of your end step, exile up to one target creature card
//! from an opponent's graveyard. If you do, create a token that's a copy of this creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Uchuulon
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&permanents(Filter::AnyOf(&[
                Filter::All(&[Filter::Subtype(Subtype::Crab), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Subtype(Subtype::Ooze), Filter::Whose(&Players::You)]),
                Filter::All(&[
                    Filter::Subtype(Subtype::Horror),
                    Filter::Whose(&Players::You),
                ]),
            ]))))],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Owned(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                exile(target()),
                if_then(Condition::Did, &create_copy(you(), this())),
            ])),
    ])
    .flavor_words(&[FlavorWord::new(1, "Horrific Symbiosis")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
