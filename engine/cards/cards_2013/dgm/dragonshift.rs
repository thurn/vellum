// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonshift {1}{U}{R}
//! Instant
//!
//! Until end of turn, target creature you control becomes a blue and red Dragon with base power and
//! toughness 4/4, loses all abilities, and gains flying.
//! Overload {3}{U}{U}{R}{R} (You may cast this spell for its overload cost. If you do, change
//! "target" in its text to "each.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DRAGON: &[Modification] = &[
    Modification::SetColors(Colors::BLUE.union(Colors::RED)),
    Modification::SetSubtype(Subtype::Dragon),
    Modification::LoseAllAbilities,
    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
    Modification::AddKeywords(Keywords::FLYING),
];

pub static CARD: CardDef = Printed::Dragonshift
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&modify(target(), DRAGON, Duration::EndOfTurn)),
        Ability::spell().effect(&modify(
            permanents(creature_you_control()),
            DRAGON,
            Duration::EndOfTurn,
        )),
    ])
    .casting(&[CastingOption::overload(mana("{3}{U}{U}{R}{R}"), 1)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a Food Golem keeps Food and becomes a Dragon")
                .interaction(&["Gingerbrute", "Volcanic Island"])
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        "Volcanic Island",
                        "Volcanic Island",
                        "Volcanic Island",
                        "Gingerbrute",
                    ],
                )
                .hand(P0, &["Dragonshift"])
                .library(P0, &[Card::Island; 10])
                .library(P1, &[Card::Island; 10])
                .actions(&[
                    Action::cast(P0, "Dragonshift"),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Subtype {
                        player: P0,
                        card: "Gingerbrute",
                        subtype: Subtype::Food,
                        has: true,
                    }),
                    Action::assert(Assertion::Creature {
                        player: P0,
                        card: "Gingerbrute",
                        creature: true,
                    }),
                    Action::assert(Assertion::Subtype {
                        player: P0,
                        card: "Gingerbrute",
                        subtype: Subtype::Dragon,
                        has: true,
                    }),
                    Action::assert(Assertion::Subtype {
                        player: P0,
                        card: "Gingerbrute",
                        subtype: Subtype::Golem,
                        has: false,
                    }),
                ]),
        ];
}
