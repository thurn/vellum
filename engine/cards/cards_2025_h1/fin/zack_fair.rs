// Generated from the card store by `just card header`: notes go below the end marker.
//! Zack Fair {W}
//! Legendary Creature — Human Soldier, 0/1
//!
//! Zack Fair enters with a +1/+1 counter on it.
//! {1}, Sacrifice Zack Fair: Target creature you control gains indestructible until end of turn.
//! Put Zack Fair's counters on that creature and attach an Equipment that was attached to Zack Fair
//! to that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZackFair
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                    Duration::EndOfTurn,
                ),
                put_counters_of(this(), target()),
                choose(
                    you(),
                    Objects::WasAttachedToThis(&Filter::Subtype(Subtype::Equipment)),
                    Prompt::new(Purpose::AttachWhich).most(1),
                ),
                attach(those(), target()),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Zack Fair moves one Equipment and his counters to the creature he protects")
            .interaction(&[Card::GolemSkinGauntlets, Card::ShortSword, Card::Squire])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Squire,
                    Card::ShortSword,
                    Card::GolemSkinGauntlets,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[Card::ZackFair])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::ZackFair),
                Action::activate(P0, Card::ShortSword, 1),
                Action::choose(P0, DecisionKind::Target, Card::ZackFair),
                Action::pass(P0),
                Action::activate(P0, Card::GolemSkinGauntlets, 1),
                Action::choose(P0, DecisionKind::Target, Card::ZackFair),
                Action::pass(P0),
                Action::activate(P0, Card::ZackFair, 1),
                Action::choose(P0, DecisionKind::Target, Card::Squire),
                Action::choose(P0, DecisionKind::ChooseObject, Card::ShortSword),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::Squire,
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(Card::ShortSword),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(0),
                        types: vellum_card::Types(1),
                        subtypes: vellum_card::Subtypes([33_554_432, 0, 0, 0, 0, 0, 0, 0, 0]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(0),
                        damage: 0,
                        attached_to: Some(SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some(Card::Squire),
                            index: 0,
                        }),
                        enchanted_player: None,
                        pt: None,
                    },
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(Card::GolemSkinGauntlets),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(0),
                        types: vellum_card::Types(1),
                        subtypes: vellum_card::Subtypes([33_554_432, 0, 0, 0, 0, 0, 0, 0, 0]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(0),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: None,
                    },
                }),
            ]),
        Scenario::new("Zack Fair moves Splendor Mare's lifelink counter along with his own")
            .interaction(&[Card::SplendorMare, Card::Squire])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Squire,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[Card::ZackFair, Card::SplendorMare])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::ZackFair),
                Action::pass(P0),
                Action::activate(P0, Card::SplendorMare, 0),
                Action::choose(P0, DecisionKind::Target, Card::ZackFair),
                Action::pass(P0),
                Action::pass(P0),
                Action::activate(P0, Card::ZackFair, 1),
                Action::choose(P0, DecisionKind::Target, Card::Squire),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::Squire,
                    kind: CounterKind::PlusOne,
                    count: 1,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: Card::Squire,
                    kind: CounterKind::Lifelink,
                    count: 1,
                }),
            ]),
    ];
}
