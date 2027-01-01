// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra, Pyromaster {2}{R}{R}
//! Legendary Planeswalker — Chandra, loyalty 4
//!
//! +1: Chandra deals 1 damage to target player or planeswalker and 1 damage to up to one target
//! creature that player or that planeswalker's controller controls. That creature can't block this
//! turn.
//! 0: Exile the top card of your library. You may play it this turn.
//! −7: Exile the top ten cards of your library. Choose an instant or sorcery card exiled this way
//! and copy it three times. You may cast the copies without paying their mana costs.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

/// "Target player or planeswalker" and "up to one target creature that player or that planeswalker's
/// controller controls".
const TARGETS: &[TargetSpec] = &[
    TargetSpec::one(
        TargetKind::PermanentOrPlayer,
        Filter::Types(Types::PLANESWALKER),
    ),
    TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
        .controlled_with_target(0),
];

pub static CARD: CardDef = Printed::ChandraPyromaster
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .targeting(TARGETS)
            .effect(&sequence(&[
                Effect::Damage(DamageInstruction::DealDamageSplit {
                    from: this(),
                    parts: &[
                        (Recipients::target(SpecIx::new(0)), Amount::Fixed(1)),
                        (Recipients::Permanents(nth_target(1)), Amount::Fixed(1)),
                    ],
                }),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Block(nth_target(1)),
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::activated(Cost::loyalty(0)).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
        Ability::activated(Cost::loyalty(-7)).effect(&sequence(&[
            exile(top_of_library(&you(), 10)),
            choose_cards_among(
                you(),
                Objects::Matching(&Objects::ExiledThisWay, instant_or_sorcery()),
                1,
            ),
            for_each_object(
                those(),
                &do_times(&Amount::Fixed(3), &may_cast_copy_free(you(), Objects::Each)),
            ),
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(2, Reference::That(ReferenceNoun::Creature))]),
        Wording::of(1).refers(&[(0, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Chandra's exiled Ancestral Vision can't be cast without a mana cost")
            .interaction(&[Card::AncestralVision])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[Card::ChandraPyromaster, Card::Mountain, Card::Mountain],
            )
            .library(
                P0,
                &[
                    Card::AncestralVision,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[Card::SilvercoatLion])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::activate(P0, Card::ChandraPyromaster, 1),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::ChandraPyromaster,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::AncestralVision),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some(Card::AncestralVision),
                    count: 1,
                }),
            ]),
        Scenario::new("Chandra's exiled card can be cast that turn")
            .interaction(&[Card::MizziumMortars])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[Card::ChandraPyromaster, Card::Mountain, Card::Mountain],
            )
            .library(
                P0,
                &[
                    Card::MizziumMortars,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[Card::SilvercoatLion])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::activate(P0, Card::ChandraPyromaster, 1),
                Action::cast(P0, Card::MizziumMortars),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::ChandraPyromaster,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::MizziumMortars),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: Card::SilvercoatLion,
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(Card::SilvercoatLion),
                    count: 1,
                }),
            ]),
    ];
}
