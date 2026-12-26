// Generated from the card store by `just card header`: notes go below the end marker.
//! Scuttlemutt {3}
//! Artifact Creature — Scarecrow, 2/2
//!
//! {T}: Add one mana of any color.
//! {T}: Target creature becomes the color or colors of your choice until end of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Scuttlemutt
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::Choice(ChoiceEffect::ChooseColors),
                modify(
                    target(),
                    &[Modification::Chosen {
                        kind: ChosenKind::Color,
                        set: true,
                    }],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SCUTTLEMUTT: &str = Card::Scuttlemutt;
    const MYR: &str = Card::GoldMyr;

    pub const SCENARIOS: &[Scenario] = &[
        // Ruling: "The target creature has only the colors Scuttlemutt gives it".
        Scenario::new("Scuttlemutt makes a creature two colors")
            .interaction(&[MYR])
            .battlefield(P0, &[SCUTTLEMUTT, MYR])
            .actions(&[
                ME.activates(SCUTTLEMUTT, 1),
                ME.targets(MYR),
                Resolve,
                ME.chooses_color(Colors::WHITE),
                // Blue, the second of the five colors.
                ME.answers(DecisionKind::ChooseUpTo, Pick::Number { n: 1 }),
                ME.answers(DecisionKind::ChooseUpTo, Pick::Done),
                ME.colored(Zone::Battlefield, MYR, Colors::WHITE.union(Colors::BLUE)),
            ]),
    ];
}
