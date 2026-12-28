// Generated from the card store by `just card header`: notes go below the end marker.
//! Open the Omenpaths {2}{R}
//! Instant
//!
//! Choose one —
//! • Add two mana of any one color and two mana of any other color. Spend this mana only to cast
//! creature or enchantment spells.
//! • Creatures you control get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OpenTheOmenpaths
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::Mana(ManaGain::TwoColors(&TwoColorMana {
                player: Players::You,
                first: 2,
                second: 2,
                spent_only: Some(&ManaRestriction {
                    cast: Filter::Types(Types::CREATURE.union(Types::ENCHANTMENT)),
                    from: ZoneSet::ALL,
                    also: AlsoPays::Nothing,
                    rider: None,
                }),
            })),
            &[],
        ),
        Mode::new(
            &modify(
                permanents(creature_you_control()),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OPEN: &str = Card::OpenTheOmenpaths;
    const BEARS: &str = Card::GrizzlyBears;
    // {G}{G}, so only one way to pay for it from two green and two white.
    const TUSKER: &str = Card::KalonianTusker;
    const LANDS: &[&str] = &[Card::Mountain, Card::Mountain, Card::Mountain];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("two mana of one color and two of another cast a creature")
            .interaction(&[TUSKER])
            .hand(P0, &[OPEN, TUSKER])
            .battlefield(P0, LANDS)
            .actions(&[
                ME.casts(OPEN),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                Resolve,
                ME.chooses_color(Colors::GREEN),
                ME.chooses_color(Colors::WHITE),
                ME.casts(TUSKER),
                Resolve,
                ME.controls(TUSKER, 1),
            ]),
        Scenario::new("creatures get +1/+0")
            .hand(P0, &[OPEN])
            .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain, BEARS])
            .actions(&[
                ME.casts(OPEN),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                Resolve,
                ME.pt(BEARS, 3, 2),
            ]),
    ];
}
