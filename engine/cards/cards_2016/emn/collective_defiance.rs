// Generated from the card store by `just card header`: notes go below the end marker.
//! Collective Defiance {1}{R}{R}
//! Sorcery
//!
//! Escalate {1} (Pay this cost for each mode chosen beyond the first.)
//! Choose one or more —
//! • Target player discards all the cards in their hand, then draws that many cards.
//! • Collective Defiance deals 4 damage to target creature.
//! • Collective Defiance deals 3 damage to target opponent or planeswalker.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CollectiveDefiance
    .abilities(&[Ability::modal(
        &Modal::choose(
            ModeCount::range(1, 3),
            &[
                Mode::new(
                    &sequence(&[
                        Effect::Discard {
                            player: target_player(),
                            count: Amount::Count(&hand_of(&const { target_player() })),
                        },
                        Effect::Draw {
                            player: target_player(),
                            count: Amount::ThatMany,
                        },
                    ]),
                    &[TargetSpec::player()],
                ),
                Mode::new(
                    &Effect::DealDamage {
                        to: Recipients::Permanents(target()),
                        amount: Amount::Fixed(4),
                    },
                    &[TargetSpec::creature()],
                ),
                Mode::new(
                    &deal_damage_to_any_target(3),
                    &[TargetSpec::one(
                        TargetKind::PermanentOrOpponent,
                        Filter::Types(Types::PLANESWALKER),
                    )],
                ),
            ],
        )
        .escalating(mana("{1}")),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD: &str = Card::CollectiveDefiance;
    /// The mode printed at `index`, counted from 0.
    const fn mode(index: u8) -> Action {
        ME.answers(DecisionKind::Mode, Pick::Number { n: index as u64 })
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Collective Defiance with all three modes redraws, burns and hits the face")
            .hand(P0, &[CARD])
            .battlefield(P0, &[Card::Mountain; 5])
            .hand(P1, &[Card::Forest, Card::Forest])
            .library(P1, &[Card::Island, Card::Island, Card::Island])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(CARD),
                mode(0),
                mode(1),
                mode(2),
                ME.targets_player(THEM),
                Resolve,
                THEM.has(Zone::Graveyard, Card::Forest, 2),
                THEM.has(Zone::Hand, Card::Island, 2),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                THEM.life(17),
            ]),
        Scenario::new("Collective Defiance draws for cards that Rest in Peace exiles")
            .interaction(&[Card::RestInPeace])
            .hand(P0, &[CARD])
            .battlefield(P0, &[Card::Mountain; 3])
            .battlefield(P1, &[Card::RestInPeace])
            .hand(P1, &[Card::Forest, Card::Forest])
            .library(P1, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                ME.casts(CARD),
                mode(0),
                ME.targets_player(THEM),
                Resolve,
                THEM.has(Zone::Exile, Card::Forest, 2),
                THEM.has(Zone::Hand, Card::Island, 2),
            ]),
    ];
}
