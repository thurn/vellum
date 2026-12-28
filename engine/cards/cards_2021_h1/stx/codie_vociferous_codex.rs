// Generated from the card store by `just card header`: notes go below the end marker.
//! Codie, Vociferous Codex {3}
//! Legendary Artifact Creature — Book Construct, 1/4
//!
//! You can't cast permanent spells.
//! {4}, {T}: Add {W}{U}{B}{R}{G}. When you next cast a spell this turn, exile cards from the top of
//! your library until you exile an instant or sorcery card with lesser mana value. Until end of
//! turn, you may cast that card without paying its mana cost. Put each other card exiled this way
//! on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An instant or sorcery card with lesser mana value" than the spell that was cast.
const LESSER: Filter = Filter::All(&[
    instant_or_sorcery(),
    Filter::Stat {
        stat: Stat::ManaValue,
        cmp: Comparison::LessThan,
        value: StatValue::Amount(&Amount::ManaValue(Objects::TriggeredOn)),
    },
]);

pub static CARD: CardDef = Printed::CodieVociferousCodex
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(Filter::Types(Types::PERMANENT)),
            when: When::Never,
        }),
        Ability::mana_of_then(
            Cost::of(mana("{4}"), &[CostPart::TAP]),
            &[
                Term::one(ManaColor::White),
                Term::one(ManaColor::Blue),
                Term::one(ManaColor::Black),
                Term::one(ManaColor::Red),
                Term::one(ManaColor::Green),
            ],
            &sequence(&[Effect::Mana(ManaGain::Product { player: you() }), delay(2)]),
        ),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any).next_this_turn()).effect(
            &sequence(&[
                Effect::ExileUntil {
                    player: you(),
                    matching: ExileMatch::Card {
                        filter: instant_or_sorcery(),
                        below: Some(Amount::ManaValue(Objects::TriggeredOn)),
                    },
                    when_found: &permit_cast(you(), those(), Duration::EndOfTurn, CastTerms::FREE),
                },
                // The exiling stops at the first card that passes, so the others are those that don't.
                Effect::PutIntoLibrary {
                    objects: Objects::Matching(&Objects::Those, Filter::Not(&LESSER)),
                    position: LibraryPosition::BottomRandom,
                },
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CODIE: &str = Card::CodieVociferousCodex;

    const LIBRARY: &[&str] = &[
        Card::Island,
        Prop::Removal,
        Prop::Regeneration,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
    ];

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Five colors of mana, and a cheaper instant to cast for nothing")
                .battlefield(
                    P0,
                    &[
                        CODIE,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[Prop::UntargetedSpell])
                .library(P0, LIBRARY)
                .library(P1, LIBRARY)
                .actions(&[
                    ME.activates(CODIE, 1),
                    ME.mana(ManaColor::White, 1),
                    ME.mana(ManaColor::Blue, 1),
                    ME.mana(ManaColor::Black, 1),
                    ME.mana(ManaColor::Red, 1),
                    ME.mana(ManaColor::Green, 1),
                    ME.casts(Prop::UntargetedSpell),
                    ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
                    // The other instant costs as much as the spell.
                    Resolve,
                    ME.has(Zone::Exile, Prop::Regeneration, 1),
                    ME.has_cards(Zone::Exile, 1),
                    ME.has_cards(Zone::Library, 7),
                    ME.casts(Prop::Regeneration),
                    ME.has_cards(Zone::Exile, 0),
                ]),
        ];
}
