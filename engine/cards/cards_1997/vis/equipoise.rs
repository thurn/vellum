// Generated from the card store by `just card header`: notes go below the end marker.
//! Equipoise {2}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, for each land target player controls in excess of the number
//! you control, choose a land that player controls, then the chosen permanents phase out. Repeat
//! this process for artifacts and creatures. (While they're phased out, they're treated as though
//! they don't exist. They phase in before that player untaps during their next untap step.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Equipoise
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                Effect::ChooseCards {
                    player: you(),
                    among: permanents_controlled_by(&target_player(), Filter::Types(Types::LAND)),
                    count: Amount::Difference(
                        &Amount::Count(&permanents_controlled_by(
                            &target_player(),
                            Filter::Types(Types::LAND),
                        )),
                        &Amount::Count(&permanents_controlled_by(
                            &Players::You,
                            Filter::Types(Types::LAND),
                        )),
                    ),
                    limit: PickLimit::Exactly,
                    prompt: Prompt::new(Purpose::Choose),
                },
                phase_out(those()),
                Effect::ChooseCards {
                    player: you(),
                    among: permanents_controlled_by(
                        &target_player(),
                        Filter::Types(Types::ARTIFACT),
                    ),
                    count: Amount::Difference(
                        &Amount::Count(&permanents_controlled_by(
                            &target_player(),
                            Filter::Types(Types::ARTIFACT),
                        )),
                        &Amount::Count(&permanents_controlled_by(
                            &Players::You,
                            Filter::Types(Types::ARTIFACT),
                        )),
                    ),
                    limit: PickLimit::Exactly,
                    prompt: Prompt::new(Purpose::Choose),
                },
                phase_out(those()),
                Effect::ChooseCards {
                    player: you(),
                    among: permanents_controlled_by(
                        &target_player(),
                        Filter::Types(Types::CREATURE),
                    ),
                    count: Amount::Difference(
                        &Amount::Count(&permanents_controlled_by(
                            &target_player(),
                            Filter::Types(Types::CREATURE),
                        )),
                        &Amount::Count(&permanents_controlled_by(
                            &Players::You,
                            Filter::Types(Types::CREATURE),
                        )),
                    ),
                    limit: PickLimit::Exactly,
                    prompt: Prompt::new(Purpose::Choose),
                },
                phase_out(those()),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
