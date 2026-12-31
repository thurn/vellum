// Generated from the card store by `just card header`: notes go below the end marker.
//! Venser, Fervent Forger {4}{R}{R}
//! Legendary Creature — Human Sorcerer, 5/3
//!
//! Flash
//! When Venser enters, choose one —
//! • Copy target instant or sorcery spell an opponent controls twice. You may choose new targets
//! for the copies.
//! • Create two tokens that are copies of target permanent an opponent controls. They gain haste.
//! At the beginning of the next end step, sacrifice them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(
        &copy_spell_times(target(), Amount::Fixed(2)),
        &[TargetSpec::one(
            TargetKind::Spell,
            Filter::All(&[instant_or_sorcery(), Filter::Whose(&Players::EachOpponent)]),
        )],
    ),
    Mode::new(
        &sequence(&[
            create_copies_arriving(you(), target(), Amount::Fixed(2), None, &Arrival::NONE),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::Indefinite,
            ),
            delay_with(1, those()),
        ]),
        &[TargetSpec::permanent(Filter::Whose(&Players::EachOpponent))],
    ),
]);

pub static CARD: CardDef = Printed::VenserFerventForger
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&MODAL),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("venser cannot copy its controller's own spell")
            .interaction(&["Shock"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    "Mountain", "Mountain", "Mountain", "Mountain", "Mountain", "Mountain",
                    "Mountain",
                ],
            )
            .hand(P0, &["Venser, Fervent Forger", "Shock"])
            .library(P0, &["Island"; 20])
            .battlefield(P1, &["Grizzly Bears"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Shock"),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::cast(P0, "Venser, Fervent Forger"),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Venser, Fervent Forger",
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Shock"),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 18,
                }),
            ]),
        Scenario::new("venser flashed in response copies an opponent's bolt twice over")
            .interaction(&["Lightning Bolt"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    "Mountain", "Mountain", "Mountain", "Mountain", "Mountain", "Mountain",
                ],
            )
            .hand(P0, &["Venser, Fervent Forger"])
            .library(P0, &["Island"; 20])
            .battlefield(P1, &["Mountain"])
            .hand(P1, &["Lightning Bolt"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::cast(P1, "Lightning Bolt"),
                Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::cast(P0, "Venser, Fervent Forger"),
                Action::answer(P0, DecisionKind::Mode, Pick::Number { n: 0 }),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Venser, Fervent Forger",
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Lightning Bolt"),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 17,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 14,
                }),
            ]),
    ];
}
