// Generated from the card store by `just card header`: notes go below the end marker.
//! Omnath, Locus of All {W}{U}{B/P}{R}{G}
//! Legendary Creature — Phyrexian Elemental, 4/4
//!
//! If you would lose unspent mana, that mana becomes black instead.
//! At the beginning of your first main phase, look at the top card of your library. You may reveal
//! that card if it has three or more colored mana symbols in its mana cost. If you do, add three
//! mana in any combination of its colors and put it into your hand. If you don't reveal it, put it
//! into your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OmnathLocusOfAll
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::unspent_mana_becomes(ManaColor::Black)),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, you())).effect(&sequence(&[
            look_at(you(), top_of_library(&Players::You, 1)),
            if_then(
                Condition::ColoredManaSymbolsAtLeast(those(), 3),
                &sequence(&[
                    may(you(), &reveal(those())),
                    if_then(
                        Condition::Did,
                        &add_mana_in_any_combination_of(you(), those(), Amount::Fixed(3)),
                    ),
                ]),
            ),
            return_to_hand(top_of_library(&Players::You, 1)),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OMNATH: &str = Card::OmnathLocusOfAll;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("life pays for the black symbol among the five colors")
            .battlefield(
                P0,
                &[Card::Plains, Card::Island, Card::Mountain, Card::Forest],
            )
            .hand(P0, &[OMNATH])
            .actions(&[
                ME.casts(OMNATH),
                Resolve,
                ME.controls(OMNATH, 1),
                ME.life(18),
            ]),
        Scenario::new("a revealed card gives mana of its colors, which then turns black")
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[OMNATH])
            .library(P0, &[Card::Island, OMNATH, Card::Island])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.yes(),
                ME.chooses_color(Colors::BLUE),
                ME.chooses_color(Colors::BLUE),
                ME.chooses_color(Colors::GREEN),
                ME.mana(ManaColor::Blue, 2),
                ME.mana(ManaColor::Green, 1),
                ME.has(Zone::Hand, OMNATH, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.mana(ManaColor::Blue, 0),
                ME.mana(ManaColor::Black, 3),
            ]),
        Scenario::new("a card that is not revealed goes into hand and gives no mana")
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[OMNATH])
            .library(P0, &[Card::Island, OMNATH, Card::Island])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.no(),
                ME.mana(ManaColor::Blue, 0),
                ME.has(Zone::Hand, OMNATH, 1),
            ]),
        Scenario::new("a card with too few colored symbols goes into hand unasked")
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[OMNATH])
            .library(P0, &[Card::Island, Prop::Instant, Card::Island])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.has(Zone::Hand, Prop::Instant, 1),
                ME.mana(ManaColor::Red, 0),
            ]),
    ];
}
