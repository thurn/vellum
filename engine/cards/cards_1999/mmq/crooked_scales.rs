// Generated from the card store by `just card header`: notes go below the end marker.
//! Crooked Scales {4}
//! Artifact
//!
//! {4}, {T}: Flip a coin. If you win the flip, destroy target creature an opponent controls. If you
//! lose the flip, destroy target creature you control unless you pay {3} and repeat this process.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrookedScales
    .abilities(
        &[Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .targeting(&[
                TargetSpec::permanent(Filter::All(&[
                    creature(),
                    Filter::Whose(&Players::EachOpponent),
                ])),
                TargetSpec::permanent(creature_you_control()),
            ])
            // Losing again asks for {3} again, about the same two targets.
            .effect(&repeat_if_paid(&sequence(&[
                flip_coin(you()),
                if_else(
                    if_you_win_the_flip(),
                    &destroy(target()),
                    &unless_pays(&destroy(nth_target(1)), you(), mana("{3}")),
                ),
            ])))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SCALES: &str = Card::CrookedScales;
    const BEARS: &str = Prop::GreenCreature;
    const ELK: &str = Prop::Vanilla;
    const ISLAND: &str = Card::Island;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Declining after a lost flip destroys your creature")
                .seed(4)
                .battlefield(
                    P0,
                    &[
                        SCALES, BEARS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
                    ],
                )
                .battlefield(P1, &[ELK])
                .actions(&[
                    ME.activates(SCALES, 0),
                    Resolve,
                    ME.no(),
                    ME.has(Zone::Graveyard, BEARS, 1),
                    THEM.controls(ELK, 1),
                ]),
        ];
}
