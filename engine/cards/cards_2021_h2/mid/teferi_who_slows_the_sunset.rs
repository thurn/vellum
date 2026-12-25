// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi, Who Slows the Sunset {2}{W}{U}
//! Legendary Planeswalker — Teferi, loyalty 4
//!
//! +1: Choose up to one target artifact, up to one target creature, and up to one target land.
//! Untap the chosen permanents you control. Tap the chosen permanents you don't control. You gain 2
//! life.
//! −2: Look at the top three cards of your library. Put one of them into your hand and the rest on
//! the bottom of your library in any order.
//! −7: You get an emblem with "Untap all permanents you control during each opponent's untap step"
//! and "You draw a card during each opponent's draw step."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The three targets of +1, of which one permanent can be several.
const CHOSEN: Objects = Objects::And(&target(), &Objects::And(&nth_target(1), &nth_target(2)));

/// "Untap all permanents you control during each opponent's untap step."
static UNTAPS_WITH_OPPONENTS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::UntapDuringUntapStepOf {
        objects: permanents(yours()),
        players: Players::EachOpponent,
    },
    when: When::AsUsual,
};

/// "You draw a card during each opponent's draw step."
static DRAWS_WITH_OPPONENTS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::DrawDuringDrawStepOf(Players::EachOpponent),
    when: When::AsUsual,
};

pub static EMBLEM: CardDef = card(
    "Teferi, Who Slows the Sunset Emblem",
    &[Face::EMPTY.abilities(&[
        Ability::rule_change(&UNTAPS_WITH_OPPONENTS),
        Ability::rule_change(&DRAWS_WITH_OPPONENTS),
    ])],
);

pub static CARD: CardDef = Printed::TeferiWhoSlowsTheSunset
    .abilities(&[
        Ability::loyalty(1)
            .targeting(&[
                TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT)),
                TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)),
                TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::LAND)),
            ])
            .effect(&sequence(&[
                Effect::Untap(matching(&CHOSEN, yours())),
                Effect::Tap(matching(&CHOSEN, Filter::Not(&yours()))),
                gain_life(you(), 2),
            ])),
        Ability::loyalty(-2).effect(&dig(you(), 3, taken_into_hand(1), LibraryOrder::Any)),
        Ability::loyalty(-7).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .card()
    .creating(&[&EMBLEM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TEFERI: &str = Card::TeferiWhoSlowsTheSunset;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Teferi's +1 untaps your permanents and taps the others")
            .permanents(
                P0,
                &[
                    Permanent::new(TEFERI),
                    Permanent::new(Prop::Artifact).tapped(),
                    Permanent::new(Card::Island).tapped(),
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.activates(TEFERI, 0),
                ME.target_count(1),
                ME.target_count(1),
                ME.target_count(1),
                Resolve,
                ME.tapped(Prop::Artifact, 0),
                ME.tapped(Card::Island, 0),
                THEM.tapped(Prop::Vanilla, 1),
                ME.life(22),
            ]),
        // The ruling: "They will draw a card during their draw step and then you will draw a card
        // during their draw step. No player gets priority to cast spells or activate abilities
        // between those card draws."
        Scenario::new("Teferi's emblem untaps and draws in the opponent's turn")
            .permanents(
                P0,
                &[
                    Permanent::new(TEFERI).counters(CounterKind::Loyalty, 7),
                    Permanent::new(Card::Island).tapped(),
                    Permanent::new(Prop::Vanilla).tapped(),
                ],
            )
            .library(P0, &[Card::Plains; 3])
            .permanents(P1, &[Permanent::new(Card::Forest).tapped()])
            .library(P1, &[Card::Forest; 3])
            .actions(&[
                ME.activates(TEFERI, 2),
                Resolve,
                advance_to(2, TurnStep::Upkeep),
                ME.tapped(Card::Island, 0),
                ME.tapped(Prop::Vanilla, 0),
                THEM.tapped(Card::Forest, 0),
                ME.has_cards(Zone::Hand, 0),
                advance_to(2, TurnStep::Draw),
                stack(0),
                ME.has_cards(Zone::Hand, 1),
                THEM.has_cards(Zone::Hand, 1),
                // One card alone in your own draw step.
                advance_to(3, TurnStep::PrecombatMain),
                ME.has_cards(Zone::Hand, 2),
                THEM.has_cards(Zone::Hand, 1),
            ]),
    ];
}
