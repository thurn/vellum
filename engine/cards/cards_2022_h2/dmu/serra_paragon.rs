// Generated from the card store by `just card header`: notes go below the end marker.
//! Serra Paragon {2}{W}{W}
//! Creature — Angel, 3/4
//!
//! Flying
//! Once during each of your turns, you may play a land from your graveyard or cast a permanent
//! spell with mana value 3 or less from your graveyard. If you do, it gains "When this permanent is
//! put into a graveyard from the battlefield, exile it and you gain 2 life."
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerraParagon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::play_from_graveyard_each_turn(&GraveyardPlay {
        spells: Filter::All(&[Filter::Types(Types::PERMANENT), mana_value_at_most(3)]),
        changed: &[Modification::grant(0)],
    })])
    .grants(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        exile(Objects::TriggeredOnIn(Zone::Graveyard)),
        gain_life(you(), 2),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Serra Paragon gives Mox Pearl cast from the graveyard its exile ability")
            .interaction(&[Card::Naturalize, Card::MoxPearl])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Forest, Card::SerraParagon])
            .hand(P0, &[Card::Naturalize])
            .graveyard(P0, &[Card::MoxPearl])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::MoxPearl),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::Naturalize),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 22,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::MoxPearl,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::MoxPearl),
                    count: 1,
                }),
            ]),
        Scenario::new(
            "Serra Paragon's land from the graveyard is exiled when Sinkhole destroys it",
        )
        .interaction(&[Card::Sinkhole])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[Card::SnowCoveredSwamp, Card::SerraParagon])
        .hand(P0, &[Card::Sinkhole])
        .graveyard(P0, &[Card::Swamp])
        .library(P0, &[Card::Island; 20])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::PlayLand {
                player: P0,
                card: Card::Swamp,
            },
            Action::pass(P0),
            Action::answer(P0, DecisionKind::Attacker, Pick::Done),
            Action::cast(P0, Card::Sinkhole),
            Action::choose(P0, DecisionKind::Target, Card::Swamp),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::End,
            },
            Action::assert(Assertion::Life {
                player: P0,
                life: 22,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Exile,
                card: Some(Card::Swamp),
                count: 1,
            }),
        ]),
    ];
}
