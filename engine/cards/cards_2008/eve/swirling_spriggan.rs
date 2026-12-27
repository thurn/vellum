// Generated from the card store by `just card header`: notes go below the end marker.
//! Swirling Spriggan {2}{G}{G}
//! Creature — Goblin Shaman, 3/3
//!
//! {G/U}{G/U}: Target creature you control becomes the color or colors of your choice until end of
//! turn.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwirlingSpriggan
    .abilities(&[Ability::activated(Cost::mana(mana("{G/U}{G/U}")))
        .target(&TargetSpec::permanent(creature_you_control()))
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
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPRIGGAN: &str = Card::SwirlingSpriggan;
    const MYR: &str = Card::GoldMyr;

    pub const SCENARIOS: &[Scenario] = &[
        // Ruling: "You can choose any color or combination of colors".
        Scenario::new("Swirling Spriggan makes a creature two colors")
            .interaction(&[MYR])
            .battlefield(P0, &[SPRIGGAN, MYR, Card::Forest, Card::Forest])
            .actions(&[
                ME.activates(SPRIGGAN, 0),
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
