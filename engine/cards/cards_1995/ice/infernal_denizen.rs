// Generated from the card store by `just card header`: notes go below the end marker.
//! Infernal Denizen {7}{B}
//! Creature — Demon, 5/7
//!
//! At the beginning of your upkeep, sacrifice two Swamps. If you can't, tap this creature, and an
//! opponent may gain control of a creature you control of their choice for as long as this creature
//! remains on the battlefield.
//! {T}: Gain control of target creature for as long as this creature remains on the battlefield.
// End of the generated card header.

use crate::prelude::*;

/// Offered to one opponent, who picks among your creatures.
const TAKE_ONE: Effect = sequence(&[
    choose(
        that_player(),
        permanents(creature_you_control()),
        Prompt::new(Purpose::Choose).most(1),
    ),
    modify(
        those(),
        &[Modification::ControlBy(&Players::ThatPlayer)],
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
                    Effect::FirstWilling(Players::EachOpponent, &TAKE_ONE, &sequence(&[])),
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
