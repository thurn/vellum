// Generated from the card store by `just card header`: notes go below the end marker.
//! Syrix, Carrier of the Flame {2}{B}{R}
//! Legendary Creature — Phoenix, 3/3
//!
//! Flying, haste
//! At the beginning of each end step, if a creature card left your graveyard this turn, target
//! Phoenix you control deals damage equal to its power to any target.
//! Whenever another Phoenix you control dies, you may cast this card from your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{CastTerms, SpecIx, Subject, TriggerEvent, ZoneMoves};

const PHOENIX_YOU_CONTROL: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Phoenix),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::SyrixCarrierOfTheFlame
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::You,
                    Tally::ZoneMoves(ZoneMoves::left_graveyard(&Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        nontoken(),
                    ]))),
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .targeting(&[
                TargetSpec::one(TargetKind::Permanent, PHOENIX_YOU_CONTROL),
                TargetSpec::any_target(),
            ])
            .effect(&damage_from(
                target(),
                &Recipients::target(SpecIx::new(1)),
                Amount::Power(target()),
            )),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            Subject::Another(PHOENIX_YOU_CONTROL),
        ))
        .in_graveyard()
        .effect(&may_cast_on(
            you(),
            this_card_in_graveyard(),
            &CastTerms::PLAIN,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SYRIX: &str = Card::SyrixCarrierOfTheFlame;
    const PHOENIX: &str = Card::ShardPhoenix;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Syrix deals its power in damage after a creature card left the graveyard")
            .at(1, P0, TurnStep::PostcombatMain)
            .interaction(&[Card::Cremate])
            .battlefield(P0, &[SYRIX, Card::Swamp])
            .graveyard(P0, &[Prop::Vanilla])
            .library(P0, &[Prop::Flier])
            .hand(P0, &[Card::Cremate])
            .actions(&[
                ME.casts(Card::Cremate),
                Resolve,
                ME.passes(),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
        Scenario::new("Syrix ignores a land card, and a creature card another graveyard lost")
            .at(1, P0, TurnStep::PostcombatMain)
            .interaction(&[Card::Cremate])
            .battlefield(P0, &[SYRIX, Card::Swamp, Card::Swamp])
            .graveyard(P0, &[Card::Forest])
            .graveyard(P1, &[Prop::Vanilla])
            .library(P0, &[Prop::Flier, Prop::Flier])
            .hand(P0, &[Card::Cremate, Card::Cremate])
            .actions(&[
                ME.casts(Card::Cremate),
                ME.targets(Card::Forest),
                Resolve,
                ME.casts(Card::Cremate),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
                advance_to(1, TurnStep::End),
                stack(0),
            ]),
        // Its last Phoenix died with the ability on the stack, so nothing deals the damage.
        Scenario::new("Syrix deals no damage once its Phoenix is gone")
            .at(1, P0, TurnStep::PostcombatMain)
            .interaction(&[Card::Cremate, Card::Murder])
            .battlefield(P0, &[SYRIX, Card::Swamp])
            .battlefield(P1, &[Card::Swamp; 3])
            .graveyard(P0, &[Prop::Vanilla])
            .library(P0, &[Prop::Flier])
            .hand(P0, &[Card::Cremate])
            .hand(P1, &[Card::Murder])
            .actions(&[
                ME.casts(Card::Cremate),
                Resolve,
                ME.passes(),
                THEM.passes(),
                ME.targets_player(THEM),
                THEM.casts(Card::Murder),
                Resolve,
                ME.has(Zone::Graveyard, SYRIX, 1),
                THEM.life(20),
            ]),
        Scenario::new("Syrix is cast from the graveyard after another Phoenix dies")
            .interaction(&[PHOENIX])
            .battlefield(
                P0,
                &[
                    PHOENIX,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .graveyard(P0, &[SYRIX])
            .actions(&[
                ME.activates(PHOENIX, 0),
                Resolve,
                ME.has(Zone::Graveyard, PHOENIX, 1),
                Resolve,
                ME.answers(
                    DecisionKind::CastOffer,
                    Pick::Cast {
                        card: SYRIX,
                        face: FaceIx::FRONT,
                        costs: Castings::NONE,
                    },
                ),
                Resolve,
                ME.controls(SYRIX, 1),
            ]),
        // Syrix was not in the graveyard as the other Phoenix died beside it.
        Scenario::new("Syrix is not cast after it dies together with another Phoenix")
            .interaction(&[PHOENIX, Card::Damnation])
            .battlefield(P0, &[SYRIX, PHOENIX])
            .permanents(P0, &[Permanent::new(Card::Swamp); 8])
            .hand(P0, &[Card::Damnation])
            .actions(&[
                ME.casts(Card::Damnation),
                Resolve,
                ME.has(Zone::Graveyard, SYRIX, 1),
                ME.has(Zone::Graveyard, PHOENIX, 1),
                stack(0),
            ]),
        Scenario::new("Syrix's Phoenix burns after an opponent's Cremate empties a creature card")
            .interaction(&[
                Card::FirewingPhoenix,
                Card::IllustriousHistorian,
                Card::Cremate,
            ])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[Card::SyrixCarrierOfTheFlame, Card::FirewingPhoenix])
            .graveyard(P0, &[Card::IllustriousHistorian])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::Swamp])
            .hand(P1, &[Card::Cremate])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::cast(P1, Card::Cremate),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Illustrious Historian"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Illustrious Historian"),
                    count: 0,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::pass(P1),
                Action::choose(P0, DecisionKind::Target, Card::FirewingPhoenix),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::Upkeep,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 16,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::SyrixCarrierOfTheFlame,
                    token: false,
                    power: 3,
                    toughness: 3,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::FirewingPhoenix,
                    token: false,
                    power: 4,
                    toughness: 2,
                }),
            ]),
        Scenario::new("Syrix is cast from the graveyard after another Phoenix leaves it")
            .interaction(&[Card::Shock, Card::Badlands, Card::FirewingPhoenix])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(
                P0,
                &[
                    Card::FirewingPhoenix,
                    Card::Badlands,
                    Card::Badlands,
                    Card::Badlands,
                    Card::Badlands,
                    Card::Badlands,
                ],
            )
            .hand(P0, &[Card::Shock])
            .graveyard(P0, &[Card::SyrixCarrierOfTheFlame])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::Shock),
                Action::choose(P0, DecisionKind::Target, Card::FirewingPhoenix),
                Action::pass(P0),
                Action::answer(
                    P0,
                    DecisionKind::CastOffer,
                    Pick::Cast {
                        card: Card::SyrixCarrierOfTheFlame,
                        face: FaceIx::FRONT,
                        costs: Castings::NONE,
                    },
                ),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 20,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::SyrixCarrierOfTheFlame,
                    token: false,
                    power: 3,
                    toughness: 3,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::FirewingPhoenix),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::Shock),
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: Card::Badlands,
                    count: 5,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: Card::Badlands,
                    count: 0,
                }),
            ]),
    ];
}
