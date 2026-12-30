// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Splicer {2}
//! Artifact
//!
//! {2}, {T}, Choose flying, first strike, trample, or shadow: Until end of turn, target creature
//! with the chosen ability loses it and another target creature gains it.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The ability is chosen as the Splicer is activated, so each keyword is a mode with its own
/// first target.
const FLYING: Effect = sequence(&[
    modify(
        target(),
        &[Modification::LoseKeywords(Keywords::FLYING)],
        Duration::EndOfTurn,
    ),
    modify(
        nth_target(1),
        &[Modification::AddKeywords(Keywords::FLYING)],
        Duration::EndOfTurn,
    ),
]);
const FIRST_STRIKE: Effect = sequence(&[
    modify(
        target(),
        &[Modification::LoseKeywords(Keywords::FIRST_STRIKE)],
        Duration::EndOfTurn,
    ),
    modify(
        nth_target(1),
        &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        Duration::EndOfTurn,
    ),
]);
const TRAMPLE: Effect = sequence(&[
    modify(
        target(),
        &[Modification::LoseKeywords(Keywords::TRAMPLE)],
        Duration::EndOfTurn,
    ),
    modify(
        nth_target(1),
        &[Modification::AddKeywords(Keywords::TRAMPLE)],
        Duration::EndOfTurn,
    ),
]);
const SHADOW: Effect = sequence(&[
    modify(
        target(),
        &[Modification::LoseKeywords(Keywords::SHADOW)],
        Duration::EndOfTurn,
    ),
    modify(
        nth_target(1),
        &[Modification::AddKeywords(Keywords::SHADOW)],
        Duration::EndOfTurn,
    ),
]);

pub static CARD: CardDef = Printed::PhyrexianSplicer
    .abilities(&[Ability::activated_modal(
        Cost::of(mana("{2}"), &[CostPart::TAP]),
        &Modal::choose_one(&[
            Mode::new(
                &FLYING,
                &[
                    TargetSpec::permanent(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Keywords(Keywords::FLYING),
                    ])),
                    TargetSpec::creature().distinct(),
                ],
            ),
            Mode::new(
                &FIRST_STRIKE,
                &[
                    TargetSpec::permanent(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Keywords(Keywords::FIRST_STRIKE),
                    ])),
                    TargetSpec::creature().distinct(),
                ],
            ),
            Mode::new(
                &TRAMPLE,
                &[
                    TargetSpec::permanent(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Keywords(Keywords::TRAMPLE),
                    ])),
                    TargetSpec::creature().distinct(),
                ],
            ),
            Mode::new(
                &SHADOW,
                &[
                    TargetSpec::permanent(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Keywords(Keywords::SHADOW),
                    ])),
                    TargetSpec::creature().distinct(),
                ],
            ),
        ]),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The blockers can't block a creature that has gained flying.
        Scenario::new("One creature loses flying and another gains it")
            .battlefield(
                P0,
                &[
                    Card::PhyrexianSplicer,
                    Card::Island,
                    Card::Island,
                    Prop::Vanilla,
                ],
            )
            .battlefield(P1, &[Prop::Flier, Prop::GreenCreature])
            .actions(&[
                ME.activates(Card::PhyrexianSplicer, 0),
                ME.targets(Prop::Vanilla),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
            ]),
    ];
}
