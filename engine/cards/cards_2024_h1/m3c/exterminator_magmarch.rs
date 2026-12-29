// Generated from the card store by `just card header`: notes go below the end marker.
//! Exterminator Magmarch {2}{B}{R}
//! Artifact Creature — Phyrexian Construct, 5/3
//!
//! Whenever you cast an instant or sorcery spell that targets only a single nonland permanent an
//! opponent controls, if another opponent controls one or more nonland permanents that spell could
//! target, choose one of those permanents. Copy that spell. The copy targets the chosen permanent.
//! {1}{B}: Regenerate this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONLAND: Filter = Filter::Not(&Filter::Types(Types::LAND));

/// "An instant or sorcery spell that targets only a single nonland permanent an opponent
/// controls".
const AIMED_AT_THEIRS: Trigger = Trigger::casts(
    Players::You,
    Filter::All(&[
        instant_or_sorcery(),
        Filter::Targets {
            what: &Recipients::Permanents(permanents(Filter::All(&[
                NONLAND,
                Filter::Whose(&Players::EachOpponent),
            ]))),
            only: true,
        },
    ]),
);

/// "Nonland permanents that spell could target" that another opponent controls.
const ELSEWHERE: Objects = permanents(Filter::All(&[
    NONLAND,
    Filter::Whose(&Players::EachOpponent),
    Filter::Not(&Filter::Whose(&Players::ControllerOf(Objects::Carried))),
    Filter::CouldBeTargetedBy(&Objects::TriggeredOn),
]));

static COPY: Effect = Effect::OnStack(StackEffect::CopyTargeting {
    of: Objects::TriggeredOn,
    to: Objects::Those,
});

pub static CARD: CardDef = Printed::ExterminatorMagmarch
    .abilities(&[
        Ability::triggered(&AIMED_AT_THEIRS)
            .only_if(&Condition::Compare(
                Amount::Count(&ELSEWHERE),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                choose(you(), ELSEWHERE, Prompt::new(Purpose::Choose).most(1)),
                COPY,
            ])),
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this())),
    ])
    .card();
