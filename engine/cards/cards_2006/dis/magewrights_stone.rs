// Generated from the card store by `just card header`: notes go below the end marker.
//! Magewright's Stone {2}
//! Artifact
//!
//! {1}, {T}: Untap target creature that has an activated ability with {T} in its cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagewrightsStone
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                has_tap_ability(),
            ])))
            .effect(&Effect::Untap(target()))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STONE: &str = Card::MagewrightsStone;
    const ELVES: &str = Card::LlanowarElves;

    pub const SCENARIOS: &[Scenario] = &[
        // A mana ability has {T} in its cost too, and a creature with no such ability is no target.
        Scenario::new("Magewright's Stone untaps a creature with a {T} mana ability")
            .interaction(&[ELVES])
            .permanents(
                P0,
                &[
                    Permanent::new(STONE),
                    Permanent::new(ELVES).tapped(),
                    Permanent::new(Prop::Vanilla).tapped(),
                    Permanent::new(Card::Island),
                ],
            )
            .actions(&[
                ME.activates(STONE, 0),
                Resolve,
                ME.tapped(ELVES, 0),
                ME.tapped(Prop::Vanilla, 1),
            ]),
        Scenario::new("Magewright's Stone untaps Rosheen Meanderer, whose ability costs {T}")
            .interaction(&[Card::RosheenMeanderer])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .permanents(
                P0,
                &[
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::RosheenMeanderer).tapped(),
                    Permanent::new(Card::MagewrightsStone),
                ],
            )
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::activate(P0, Card::MagewrightsStone, 0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: Card::MagewrightsStone,
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: Card::RosheenMeanderer,
                    count: 0,
                }),
            ]),
    ];
}
