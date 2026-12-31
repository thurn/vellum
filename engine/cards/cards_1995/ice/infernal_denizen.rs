// Generated from the card store by `just card header`: notes go below the end marker.
//! Infernal Denizen {7}{B}
//! Creature — Demon, 5/7
//!
//! At the beginning of your upkeep, sacrifice two Swamps. If you can't, tap this creature, and an
//! opponent may gain control of a creature you control of their choice for as long as this creature
//! remains on the battlefield.
//! {T}: Gain control of target creature for as long as this creature remains on the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An opponent may gain control of a creature you control of their choice": you choose which
/// opponent, and that player may choose one.
const TAKE_ONE: Effect = sequence(&[
    choose_player_among(you(), &Filter::Whose(&Players::EachOpponent)),
    Effect::Choose {
        player: Players::Chosen,
        among: permanents(creature_you_control()),
        prompt: Prompt::new(Purpose::Choose).most(1),
        optional: true,
        hidden: false,
    },
    modify(
        those(),
        &[Modification::ControlBy(&Players::Chosen)],
        Duration::WhileSource(SourceBound::REMAINS),
    ),
]);

pub static CARD: CardDef = Printed::InfernalDenizen
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            sacrifice_chosen(you(), Filter::Subtype(Subtype::Swamp), 2),
            // With one Swamp, it is sacrificed and you still couldn't sacrifice two.
            if_then(
                Condition::Compare(
                    Amount::Count(&Objects::Sacrificed),
                    Comparison::LessThan,
                    Amount::Fixed(2),
                ),
                &sequence(&[
                    Effect::Tap(this()),
                    TAKE_ONE,
                ]),
            ),
        ])),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::WhileSource(SourceBound::REMAINS),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
