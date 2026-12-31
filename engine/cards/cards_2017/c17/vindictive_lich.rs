// Generated from the card store by `just card header`: notes go below the end marker.
//! Vindictive Lich {3}{B}
//! Creature — Zombie Wizard, 4/1
//!
//! When this creature dies, choose one or more. Each mode must target a different player.
//! • Target opponent sacrifices a creature of their choice.
//! • Target opponent discards two cards.
//! • Target opponent loses 5 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODES: Modal = Modal::choose(
    ModeCount::range(1, 3),
    &[
        Mode::new(
            &sacrifice_chosen(target_player(), Filter::Types(Types::CREATURE), 1),
            &[TargetSpec::opponent()],
        ),
        Mode::new(&discard(target_player(), 2), &[TargetSpec::opponent()]),
        Mode::new(&lose_life(target_player(), 5), &[TargetSpec::opponent()]),
    ],
)
.distinct_targets();

pub static CARD: CardDef = Printed::VindictiveLich
    .abilities(&[Ability::triggered(&Trigger::DIES).choosing(&MODES)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Vindictive Lich's three death modes each take a different opponent")
                .interaction(&[Card::BloodflowConnoisseur, Card::LightningBolt])
                .at(1, P0, TurnStep::Upkeep)
                .seats(4)
                .life(P0, 40)
                .battlefield(P0, &[Card::VindictiveLich, Card::BloodflowConnoisseur])
                .life(P1, 40)
                .life(P2, 40)
                .hand(P2, &[Card::LightningBolt, Card::LightningBolt])
                .life(P3, 40)
                .battlefield(P3, &[Card::SilvercoatLion, Card::SilvercoatLion])
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::activate(P0, Card::BloodflowConnoisseur, 0),
                    Action::choose(P0, DecisionKind::ChooseObject, Card::VindictiveLich),
                    Action::answer(P0, DecisionKind::Mode, Pick::Number { n: 0 }),
                    Action::answer(P0, DecisionKind::Mode, Pick::Number { n: 1 }),
                    Action::answer(P0, DecisionKind::Mode, Pick::Number { n: 2 }),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P3 }),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P2 }),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::VindictiveLich),
                        count: 1,
                    }),
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::BloodflowConnoisseur,
                        token: false,
                        power: 2,
                        toughness: 2,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P3,
                        card: Card::SilvercoatLion,
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P2,
                        zone: Zone::Hand,
                        card: None,
                        count: 0,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 35,
                    }),
                ]),
        ];
}
