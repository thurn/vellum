// Generated from the card store by `just card header`: notes go below the end marker.
//! Starlight Spectacular {2}{W}{W}
//! Enchantment
//!
//! Parade! — At the beginning of combat on your turn, choose creatures you control one at a time
//! until each creature you control has been chosen. Each of those creatures gets +1/+1 until end of
//! turn for each creature chosen before it. (Places everyone! The first creature in line gets
//! +0/+0.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarlightSpectacular
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &Effect::Choice(ChoiceEffect::ModifyInChosenOrder {
                player: Players::You,
                objects: permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                then: &modify(
                    those(),
                    &[Modification::plus_pt_by(
                        &Amount::ChosenBefore,
                        &Amount::ChosenBefore,
                    )],
                    Duration::EndOfTurn,
                ),
            }),
        ),
    ])
    .flavor_words(&[FlavorWord::new(0, "Parade!")])
    .card();
