// Generated from the card store by `just card header`: notes go below the end marker.
//! Nether Traitor {B}{B}
//! Creature — Spirit, 1/1
//!
//! Haste
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! Whenever another creature is put into your graveyard from the battlefield, you may pay {B}. If
//! you do, return this card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread fbb8464812d6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NetherTraitor
    .keywords(Keywords::HASTE.union(Keywords::SHADOW))
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::PutIntoGraveyard {
                    from: Some(Zone::Battlefield),
                },
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
            .whose(Players::You)
        },
    )
    .in_graveyard()
    .effect(&sequence(&[
        may_pay(you(), mana("{B}")),
        if_then(if_you_do(), &return_to_battlefield(this())),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Nether Traitor returns when Goblin Bombardment eats a creature")
            .interaction(&[Card::GoblinBombardment])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[Card::Swamp, Card::GoblinBombardment, "Warpath Ghoul"])
            .graveyard(P0, &[Card::NetherTraitor])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::activate(P0, Card::GoblinBombardment, 0),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 19,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Warpath Ghoul"),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::NetherTraitor,
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: Card::Swamp,
                    count: 1,
                }),
            ]),
        Scenario::new("Tooth and Claw's two sacrifices leave Nether Traitor in the graveyard")
            .interaction(&[Card::ToothAndClaw])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::NetherTraitor,
                    Card::ToothAndClaw,
                    "Warpath Ghoul",
                ],
            )
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::activate(P0, Card::ToothAndClaw, 0),
                Action::choose(P0, DecisionKind::ChooseObject, "Warpath Ghoul"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Carnivore",
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Warpath Ghoul"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::NetherTraitor),
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: Card::Swamp,
                    count: 0,
                }),
            ]),
    ];
}
