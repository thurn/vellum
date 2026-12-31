// Generated from the card store by `just card header`: notes go below the end marker.
//! Bolas's Citadel {3}{B}{B}{B}
//! Legendary Artifact
//!
//! You may look at the top card of your library any time.
//! You may play lands and cast spells from the top of your library. If you cast a spell this way,
//! pay life equal to its mana value rather than pay its mana cost.
//! {T}, Sacrifice ten nonland permanents: Each opponent loses 10 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BolassCitadel
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Library),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::Any,
                pay_life: true,
            },
            when: When::AsUsual,
        }),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice_n(Filter::Not(&Filter::Types(Types::LAND)), 10),
        ]))
        .effect(&lose_life(each_opponent(), 10)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Bolas's Citadel casts Fellwar Stone from the top of the library for life")
            .interaction(&[Card::FellwarStone])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Bolas's Citadel"])
            .library(P0, &["Fellwar Stone"])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: "Fellwar Stone",
                    face: FaceIx::FRONT,
                    costs: Castings::FREE,
                },
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Fellwar Stone",
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 18,
                }),
            ]),
        Scenario::new(
            "Bolas's Citadel casts Archfiend of Ifnir from the top of the library for life",
        )
        .interaction(&[Card::ArchfiendOfIfnir])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &["Bolas's Citadel"])
        .library(P0, &["Archfiend of Ifnir"])
        .actions(&[
            Action::Cast {
                player: P0,
                card: "Archfiend of Ifnir",
                face: FaceIx::FRONT,
                costs: Castings::FREE,
            },
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PostcombatMain,
            },
            Action::assert(Assertion::Controls {
                player: P0,
                card: "Archfiend of Ifnir",
                count: 1,
            }),
            Action::assert(Assertion::Life {
                player: P0,
                life: 15,
            }),
        ]),
        Scenario::new("Bolas's Citadel casts Giant Killer from the top of the library for life")
            .interaction(&[Card::GiantKiller])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Bolas's Citadel", "Ferocious Zheng", "Plains"])
            .library(P0, &["Giant Killer"])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: "Giant Killer",
                    face: FaceIx::BACK,
                    costs: Castings::FREE,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Ferocious Zheng",
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Giant Killer"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Giant Killer"),
                    count: 0,
                }),
                Action::cast(P0, "Giant Killer"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Giant Killer",
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Ferocious Zheng"),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 17,
                }),
            ]),
    ];
}
