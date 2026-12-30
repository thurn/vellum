// Generated from the card store by `just card header`: notes go below the end marker.
//! Strength-Testing Hammer {1}
//! Artifact — Equipment
//!
//! Whenever equipped creature attacks, roll a six-sided die. That creature gets +X/+0 until end of
//! turn, where X is the result. Then if it has the greatest power or is tied for greatest power
//! among creatures on the battlefield, draw a card.
//! Equip {3}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrengthTestingHammer
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&sequence(&[
            Effect::roll_d(6, &[]),
            modify(
                Objects::TriggeredOn,
                &[Modification::plus_pt_by(
                    &Amount::ThatMany,
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Compare(
                    Amount::Power(Objects::TriggeredOn),
                    Comparison::AtLeast,
                    Amount::Greatest(Stat::Power, &permanents(creature())),
                ),
                &draw(you(), 1),
            ),
        ])),
        Ability::equip(mana("{3}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GIANT: &str = Card::HillGiant;
    const SHIKARI: &str = Card::LeoninShikari;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Hammer: a tie for greatest power draws")
            .interaction(&[GIANT])
            .rolls(&[1])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::StrengthTestingHammer,
                    Prop::Vanilla,
                ],
            )
            .battlefield(P1, &[GIANT])
            .actions(&[
                ME.activates(Card::StrengthTestingHammer, 1),
                Resolve,
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                Resolve,
                ME.pt(Prop::Vanilla, 3, 1),
                ME.has_cards(Zone::Hand, 1),
            ]),
        Scenario::new("Hammer: a larger opposing creature stops the draw")
            .interaction(&[GIANT, Card::CrawWurm])
            .rolls(&[1])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::StrengthTestingHammer,
                    Prop::Vanilla,
                ],
            )
            .battlefield(P1, &[GIANT, Card::CrawWurm])
            .actions(&[
                ME.activates(Card::StrengthTestingHammer, 1),
                Resolve,
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                Resolve,
                ME.pt(Prop::Vanilla, 3, 1),
                ME.has_cards(Zone::Hand, 0),
            ]),
        Scenario::new("Hammer: the first attacker is pumped after the Hammer moves")
            .interaction(&[GIANT, SHIKARI])
            .rolls(&[3])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::StrengthTestingHammer,
                    Prop::Vanilla,
                    SHIKARI,
                ],
            )
            .battlefield(P1, &[GIANT])
            .actions(&[
                ME.activates(Card::StrengthTestingHammer, 1),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.passes(),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.done_attacking(),
                ME.activates(Card::StrengthTestingHammer, 1),
                ME.targets(SHIKARI),
                Resolve,
                Resolve,
                ME.pt(Prop::Vanilla, 5, 1),
                ME.pt(SHIKARI, 2, 2),
                ME.has_cards(Zone::Hand, 1),
            ]),
    ];
}
