// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Intimations {2}{U}{B}{R}
//! Sorcery
//!
//! Each opponent sacrifices a creature or planeswalker of their choice, then discards a card. You
//! return a creature or planeswalker card from your graveyard to your hand, then draw a card.
//! When you cast a Bolas planeswalker spell, exile this card from your graveyard. That planeswalker
//! enters with an additional loyalty counter on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_OR_WALKER: Filter = Filter::Types(Types::CREATURE.union(Types::PLANESWALKER));
const CAST: Trigger = Trigger::casts(
    Players::You,
    Filter::All(&[
        Filter::Types(Types::PLANESWALKER),
        Filter::Subtype(Subtype::Bolas),
    ]),
);

pub static CARD: CardDef = Printed::DarkIntimations
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            sacrifice_chosen(each_opponent(), CREATURE_OR_WALKER, 1),
            discard(each_opponent(), 1),
            sequence(&[
                choose(
                    you(),
                    cards_in(Zone::Graveyard, &you(), CREATURE_OR_WALKER),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Hand, Place::None),
                ),
                return_to_hand(those()),
            ]),
            draw(you(), 1),
        ])),
        Ability::triggered(&CAST).in_graveyard().effect(&sequence(&[
            exile(this()),
            enters_with_additional(Objects::TriggeredOn, CounterKind::Loyalty, Amount::Fixed(1)),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::DarkIntimations;
    const LANDS: &[&str] = &[
        Card::Island,
        Card::Swamp,
        Card::Mountain,
        Card::Island,
        Card::Island,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Opponents sacrifice before discarding and only the caster returns and draws",
        )
        .seats(3)
        .battlefield(P0, LANDS)
        .hand(P0, &[SPELL])
        .graveyard(P0, &[Prop::Vanilla, Prop::Planeswalker])
        .library(P0, &[Card::Forest])
        .battlefield(P1, &[Prop::Flier, Prop::Planeswalker])
        .battlefield(P2, &[Prop::GreenCreature, Prop::Vanilla])
        .hand(P1, &[Card::Swamp, Card::Island])
        .hand(P2, &[Card::Mountain, Card::Plains])
        .actions(&[
            ME.casts(SPELL),
            Resolve,
            THEM.picks(Prop::Planeswalker),
            Player(P2).picks(Prop::GreenCreature),
            THEM.picks(Card::Swamp),
            Player(P2).picks(Card::Plains),
            ME.picks(Prop::Planeswalker),
            THEM.has(Zone::Graveyard, Prop::Planeswalker, 1),
            Player(P2).has(Zone::Graveyard, Prop::GreenCreature, 1),
            THEM.has(Zone::Hand, Card::Island, 1),
            Player(P2).has(Zone::Hand, Card::Mountain, 1),
            ME.has(Zone::Hand, Prop::Planeswalker, 1),
            ME.has(Zone::Hand, Card::Forest, 1),
            ME.has(Zone::Graveyard, Prop::Vanilla, 1),
        ]),
        Scenario::new("Discard and draw even when there is nothing to sacrifice or return")
            .battlefield(P0, LANDS)
            .hand(P0, &[SPELL])
            .hand(P1, &[Card::Island])
            .library(P0, &[Card::Forest])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                THEM.has(Zone::Graveyard, Card::Island, 1),
                ME.has(Zone::Hand, Card::Forest, 1),
            ]),
    ];
}
