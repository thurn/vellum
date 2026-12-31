// Generated from the card store by `just card header`: notes go below the end marker.
//! Draugr Necromancer {3}{B}
//! Snow Creature — Zombie Cleric, 4/4
//!
//! If a nontoken creature an opponent controls would die, exile that card with an ice counter on it
//! instead.
//! You may cast spells from among cards in exile your opponents own with ice counters on them, and
//! you may spend mana from snow sources as though it were mana of any color to cast those spells.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A nontoken creature an opponent controls" that would die ([CR 700.4]): the replacement
/// is of the move from the battlefield to a graveyard.
///
/// [CR 700.4]: https://yawgatog.com/resources/magic-rules/#R7004
const DYING: Filter = Filter::All(&[
    Filter::InZone(Zone::Battlefield),
    creature(),
    nontoken(),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::DraugrNecromancer
    .abilities(&[
        Ability::replacing(&Replacement::put_into_with_counter(
            &DYING,
            Zone::Graveyard,
            Zone::Exile,
            CounterKind::Ice,
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromExile {
                cards: Filter::All(&[
                    Filter::Not(&Filter::Owned(&Players::You)),
                    with_counter(CounterKind::Ice),
                ]),
                snow_as_any_color: true,
            },
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("draugr necromancer casts an exiled birgi with snow mana")
            .interaction(&["Murder", "Birgi, God of Storytelling"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    "Draugr Necromancer",
                    "Snow-Covered Swamp",
                    "Snow-Covered Swamp",
                    "Snow-Covered Swamp",
                    "Snow-Covered Swamp",
                    "Snow-Covered Swamp",
                    "Snow-Covered Swamp",
                ],
            )
            .hand(P0, &["Murder"])
            .library(P0, &["Island"; 20])
            .battlefield(P1, &["Mountain", "Mountain", "Mountain"])
            .hand(P1, &["Birgi, God of Storytelling"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P1, "Birgi, God of Storytelling"),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Murder"),
                Action::choose(P0, DecisionKind::Target, "Birgi, God of Storytelling"),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::cast(P0, "Birgi, God of Storytelling"),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Birgi, God of Storytelling",
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Birgi, God of Storytelling"),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Birgi, God of Storytelling"),
                    count: 0,
                }),
            ]),
        Scenario::new("draugr necromancer casts the front face of an exiled double faced card")
            .interaction(&["Badlands", "Murder", "Birgi, God of Storytelling"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    "Draugr Necromancer",
                    "Badlands",
                    "Badlands",
                    "Badlands",
                    "Badlands",
                    "Badlands",
                    "Badlands",
                ],
            )
            .hand(P0, &["Murder"])
            .library(P0, &["Island"; 20])
            .battlefield(P1, &["Mountain", "Mountain", "Mountain"])
            .hand(P1, &["Birgi, God of Storytelling"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P1, "Birgi, God of Storytelling"),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Murder"),
                Action::choose(P0, DecisionKind::Target, "Birgi, God of Storytelling"),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::cast(P0, "Birgi, God of Storytelling"),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Birgi, God of Storytelling",
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Birgi, God of Storytelling"),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Birgi, God of Storytelling"),
                    count: 0,
                }),
            ]),
        Scenario::new("draugr necromancer casts a creature its bolt exiled")
            .interaction(&["Lightning Bolt"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &["Draugr Necromancer", "Mountain", "Mountain", "Forest"],
            )
            .hand(P0, &["Lightning Bolt"])
            .library(P0, &["Island"; 20])
            .battlefield(P1, &["Grizzly Bears"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Lightning Bolt"),
                Action::choose(P0, DecisionKind::Target, "Grizzly Bears"),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::cast(P0, "Grizzly Bears"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Grizzly Bears"),
                    count: 0,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Grizzly Bears",
                    count: 1,
                }),
            ]),
    ];
}
