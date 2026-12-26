// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanctum Prelate {1}{W}{W}
//! Creature — Human Cleric, 2/2
//!
//! As this creature enters, choose a number.
//! Noncreature spells with mana value equal to the chosen number can't be cast.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanctumPrelate
    .abilities(&[
        Ability::replacing(&Replacement::choose_number_as_enters()),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CastSpells(Filter::All(&[
                Filter::Not(&Filter::Types(Types::CREATURE)),
                Filter::ChosenNumberIs(&[Stat::ManaValue]),
            ])),
            when: When::Never,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PRELATE: &str = Card::SanctumPrelate;
    const BOLT: &str = Card::LightningBolt;
    const LIONS: &str = Card::SavannahLions;
    const PIKER: &str = Card::GoblinPiker;
    const BLAZE: &str = Card::Blaze;

    pub const SCENARIOS: &[Scenario] = &[
        // Each player is stopped, the Prelate's controller too, and a creature spell of that
        // mana value is not.
        Scenario::new("a chosen 1 stops Lightning Bolt for both players and not Savannah Lions")
            .interaction(&[BOLT, LIONS])
            .battlefield(
                P0,
                &[Card::Plains, Card::Plains, Card::Plains, Card::Mountain],
            )
            .hand(P0, &[PRELATE, BOLT, Card::Island])
            .battlefield(P1, &[Card::Plains, Card::Mountain])
            .hand(P1, &[BOLT, LIONS])
            .library(P0, &[Card::Island])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(PRELATE),
                Resolve,
                ME.chooses_number(1),
                // P0 may pass or play the Island, and not cast Bolt with the Mountain.
                ME.deciding(DecisionKind::Priority, 2),
                ME.passes(),
                advance_to(2, TurnStep::PrecombatMain),
                // P1 may pass, play the Island drawn or cast the Lions.
                THEM.deciding(DecisionKind::Priority, 3),
                THEM.casts(LIONS),
                Resolve,
                THEM.controls(LIONS, 1),
            ]),
        // "If the chosen number is 4, a noncreature spell with mana cost {X}{R}{R} couldn't be
        // cast with X equal to 2, but it could be cast with X equal to any other number."
        Scenario::new("a chosen 3 stops Blaze with X equal to 2 and no other X")
            .interaction(&[BLAZE])
            .battlefield(P0, &[Card::Plains, Card::Plains, Card::Plains])
            .hand(P0, &[PRELATE])
            .battlefield(
                P1,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P1, &[BLAZE])
            .library(P1, &[Card::Island])
            .actions(&[
                ME.casts(PRELATE),
                Resolve,
                ME.chooses_number(3),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(BLAZE),
                // X is 0, 1 or 3.
                THEM.deciding(DecisionKind::X, 3),
                THEM.x(3),
                THEM.targets_player(ME),
                Resolve,
                ME.life(17),
            ]),
        // Each Prelate stops the number its own controller chose for it.
        Scenario::new("two Prelates stop two mana values")
            .interaction(&[BOLT, Card::StoneRain, PIKER])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[PRELATE, PRELATE])
            .battlefield(P1, &[Card::Mountain, Card::Mountain])
            .hand(P1, &[BOLT, Card::StoneRain, PIKER])
            .library(P1, &[Card::Mountain])
            .actions(&[
                ME.casts(PRELATE),
                Resolve,
                ME.chooses_number(1),
                ME.casts(PRELATE),
                Resolve,
                ME.chooses_number(3),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.plays(Card::Mountain),
                // With three Mountains P1 may pass or cast the Piker, and not cast Bolt or Stone
                // Rain.
                THEM.deciding(DecisionKind::Priority, 2),
            ]),
    ];
}
