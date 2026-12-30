// Generated from the card store by `just card header`: notes go below the end marker.
//! Nyssa of Traken {3}{U}
//! Legendary Creature — Human Scientist, 3/4
//!
//! You have no maximum hand size.
//! Sonic Booster — Whenever Nyssa of Traken attacks, sacrifice any number of artifacts. When you
//! sacrifice one or more artifacts this way, tap up to that many target creatures and draw that
//! many cards.
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Artifacts" the ability's controller controls.
const FODDER: Objects = permanents(Filter::All(&[
    Filter::AnyOf(&[Filter::Types(Types::ARTIFACT)]),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::NyssaOfTraken
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::NO_MAXIMUM_HAND_SIZE),
            when: When::AsUsual,
        }),
        whenever_attacks(&sequence(&[
            choose_any_number(
                you(),
                FODDER,
                Prompt::new(Purpose::Sacrifice),
            ),
            sacrifice(those()),
            reflexive_carrying(Condition::Did, 2, &Amount::Count(&Objects::Those)),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to_carried(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                Effect::Draw {
                    player: you(),
                    count: Amount::Carried,
                },
            ])),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .flavor_words(&[FlavorWord::new(1, "Sonic Booster")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NYSSA: &str = Card::NyssaOfTraken;
    const TRINKET: &str = Card::Ornithopter;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Nyssa of Traken draws nothing when no artifact is sacrificed")
            .battlefield(P0, &[NYSSA, TRINKET])
            .library(P0, &[Card::Forest, Card::Forest])
            .actions(&[
                ME.attacks_with(NYSSA),
                ME.done_attacking(),
                Resolve,
                ME.done_picking(),
                stack(0),
                ME.has(Zone::Hand, Card::Forest, 0),
            ]),
        // Losing one of its targets leaves the other tapped and every card drawn.
        Scenario::new("Nyssa of Traken still draws in full when one target dies")
            .interaction(&[Card::Shock, Card::HillGiant])
            .battlefield(P0, &[NYSSA, TRINKET, TRINKET, Card::Mountain])
            .battlefield(P1, &[Card::HillGiant, Card::GrizzlyBears])
            .hand(P0, &[Card::Shock])
            .library(P0, &[Card::Forest, Card::Forest, Card::Forest])
            .actions(&[
                ME.passes(),
                ME.passes(),
                ME.attacks_with(NYSSA),
                ME.done_attacking(),
                Resolve,
                ME.picks_up_to(TRINKET),
                ME.picks_up_to(TRINKET),
                ME.target_count(2),
                ME.targets(Card::HillGiant),
                ME.targets(Card::GrizzlyBears),
                ME.casts(Card::Shock),
                ME.targets(Card::GrizzlyBears),
                Resolve,
                Resolve,
                ME.has(Zone::Hand, Card::Forest, 2),
            ]),
        // The draw counts the artifacts sacrificed, however few creatures are targeted.
        Scenario::new("Nyssa of Traken draws a card for each artifact with one target")
            .interaction(&[Card::HillGiant])
            .battlefield(P0, &[NYSSA, TRINKET, TRINKET])
            .battlefield(P1, &[Card::HillGiant])
            .library(P0, &[Card::Forest, Card::Forest, Card::Forest])
            .actions(&[
                ME.attacks_with(NYSSA),
                ME.done_attacking(),
                Resolve,
                ME.picks_up_to(TRINKET),
                ME.picks_up_to(TRINKET),
                ME.target_count(1),
                ME.targets(Card::HillGiant),
                Resolve,
                ME.has(Zone::Hand, Card::Forest, 2),
                ME.has(Zone::Graveyard, TRINKET, 2),
            ]),
    ];
}
