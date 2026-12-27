// Generated from the card store by `just card header`: notes go below the end marker.
//! Remorseless Punishment {3}{B}{B}
//! Sorcery
//!
//! Target opponent loses 5 life unless that player discards two cards or sacrifices a creature or
//! planeswalker of their choice. Repeat this process once.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_OR_PLANESWALKER: Filter =
    Filter::Types(Types::CREATURE.union(Types::PLANESWALKER));

static TWO_CARDS: [CostPart; 1] = [CostPart::Chosen(
    CostAction::Discard,
    Chosen {
        zone: Zone::Hand,
        filter: Filter::Any,
        other: false,
        measure: Measure::Count(2),
    },
)];
static SACRIFICE: [CostPart; 1] = [CostPart::sacrifice(CREATURE_OR_PLANESWALKER)];
static EITHER: [Cost; 2] = [Cost::of_parts(&TWO_CARDS), Cost::of_parts(&SACRIFICE)];
static EITHER_PART: [CostPart; 1] = [CostPart::OneOf(&EITHER)];

pub static CARD: CardDef = Printed::RemorselessPunishment
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&Effect::Repeat {
            player: Players::You,
            body: &Effect::Unless {
                effect: &lose_life(target_player(), 5),
                player: target_player(),
                cost: Cost::of_parts(&EITHER_PART),
            },
            stop: Stop::Times(&Amount::Fixed(2)),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::RemorselessPunishment;
    const CREATURE: &str = Prop::GreenCreature;
    const CARD: &str = Card::HillGiant;
    const OTHER: &str = Card::Mountain;

    const fn cast(name: &'static str) -> Scenario {
        Scenario::new(name)
            .hand(P0, &[SPELL])
            .battlefield(P0, &[Card::Swamp; 5])
    }

    pub const SCENARIOS: &[Scenario] = &[
        cast("The punished opponent sacrifices once and discards two cards once")
            .battlefield(P1, &[CREATURE])
            .hand(P1, &[CARD, OTHER])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                THEM.picks_up_to(CREATURE),
                THEM.picks_up_to(CARD),
                THEM.has(Zone::Graveyard, CREATURE, 1),
                THEM.has(Zone::Graveyard, CARD, 1),
                THEM.has(Zone::Graveyard, OTHER, 1),
                THEM.life(20),
            ]),
        cast("One card can't pay, so the opponent loses 5 life twice")
            .hand(P1, &[CARD])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                THEM.has(Zone::Hand, CARD, 1),
                THEM.life(10),
            ]),
        cast("Declining both times loses 10 life and keeps everything")
            .battlefield(P1, &[CREATURE])
            .hand(P1, &[CARD, OTHER])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                THEM.done_picking(),
                THEM.done_picking(),
                THEM.controls(CREATURE, 1),
                THEM.has(Zone::Hand, CARD, 1),
                THEM.life(10),
            ]),
        cast("A player who can't be made to sacrifice or discard just loses the life")
            .battlefield(P1, &[Card::TamiyoCollectorOfTales])
            .hand(P1, &[CARD, OTHER])
            .interaction(&[Card::TamiyoCollectorOfTales])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                THEM.controls(Card::TamiyoCollectorOfTales, 1),
                THEM.has(Zone::Hand, CARD, 1),
                THEM.life(10),
            ]),
        cast("Only the targeted player of three is punished")
            .seats(3)
            .battlefield(P2, &[CREATURE])
            .hand(P1, &[CARD, OTHER])
            .actions(&[
                ME.casts(SPELL),
                ME.targets_player(Player(P2)),
                Resolve,
                Player(P2).picks_up_to(CREATURE),
                Player(P2).has(Zone::Graveyard, CREATURE, 1),
                Player(P2).life(15),
                THEM.life(20),
                THEM.has(Zone::Hand, CARD, 1),
            ]),
    ];
}
