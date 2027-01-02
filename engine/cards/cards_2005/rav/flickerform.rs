// Generated from the card store by `just card header`: notes go below the end marker.
//! Flickerform {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! {2}{W}{W}: Exile enchanted creature and all Auras attached to it. At the beginning of the next
//! end step, return that card to the battlefield under its owner's control. If you do, return the
//! other cards exiled this way to the battlefield under their owners' control attached to that
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Flickerform
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{2}{W}{W}"))).effect(&sequence(&[
            exile(Objects::And(
                &Objects::AttachedTo,
                &permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Aura),
                    Filter::AttachedTo(&Objects::AttachedTo),
                ])),
            )),
            delay_with(2, Objects::And(&Objects::AttachedTo, &Objects::Those)),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &sequence(&[
                return_to_battlefield(first_carried()),
                if_then(
                    if_you_do(),
                    &put_onto_attached(
                        &onto_battlefield(other_carried()),
                        &Filter::OneOf(&Objects::Those),
                    ),
                ),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FORM: &str = Card::Flickerform;
    const LANDS_AND_CREATURE: &[&str] = &[
        Prop::Vanilla,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Plains,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Flickerform returns the creature and then every Aura attached to it")
            .interaction(&[Card::Pacifism])
            .hand(P0, &[FORM, Card::Pacifism])
            .battlefield(P0, LANDS_AND_CREATURE)
            .actions(&[
                ME.casts(FORM),
                Resolve,
                ME.casts(Card::Pacifism),
                Resolve,
                ME.activates(FORM, 1),
                Resolve,
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                ME.has(Zone::Exile, FORM, 1),
                ME.has(Zone::Exile, Card::Pacifism, 1),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.controls(FORM, 1),
                ME.controls(Card::Pacifism, 1),
            ]),
        // What something else exiled in response is no card "exiled this way".
        Scenario::new("Flickerform returns no creature that another effect exiled in response")
            .interaction(&[Card::SwordsToPlowshares])
            .hand(P0, &[FORM])
            .battlefield(P0, LANDS_AND_CREATURE)
            .hand(P1, &[Card::SwordsToPlowshares])
            .battlefield(P1, &[Card::Plains])
            .actions(&[
                ME.casts(FORM),
                Resolve,
                ME.activates(FORM, 1),
                ME.passes(),
                THEM.casts(Card::SwordsToPlowshares),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::End),
                stack(0),
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, FORM, 1),
            ]),
        // The second ability exiles nothing, so it leaves the first one's cards alone.
        Scenario::new("Flickerform activated twice returns the creature and itself once")
            .hand(P0, &[FORM])
            .battlefield(P0, LANDS_AND_CREATURE)
            .actions(&[
                ME.casts(FORM),
                Resolve,
                ME.activates(FORM, 1),
                ME.activates(FORM, 1),
                Resolve,
                Resolve,
                advance_to(2, TurnStep::Upkeep),
                ME.controls(Prop::Vanilla, 1),
                ME.controls(FORM, 1),
            ]),
        Scenario::new("Flickerform returns a double-faced creature with its Auras")
            .interaction(&[Card::TergridGodOfFright, Card::HolyStrength])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::TergridGodOfFright,
                ],
            )
            .hand(P0, &[Card::Flickerform, Card::HolyStrength])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::Flickerform),
                Action::cast(P0, Card::HolyStrength),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::activate(P0, Card::Flickerform, 1),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Tergrid, God of Fright"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Tergrid, God of Fright"),
                    count: 0,
                }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::Upkeep,
                },
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some("Flickerform"),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(1),
                        types: vellum_card::Types(8),
                        subtypes: vellum_card::Subtypes([
                            8_796_093_022_208,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(0),
                        damage: 0,
                        attached_to: Some(SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some("Tergrid, God of Fright"),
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
                        name: Some("Holy Strength"),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(1),
                        types: vellum_card::Types(8),
                        subtypes: vellum_card::Subtypes([
                            8_796_093_022_208,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(0),
                        damage: 0,
                        attached_to: Some(SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some("Tergrid, God of Fright"),
                            index: 0,
                        }),
                        enchanted_player: None,
                        pt: None,
                    },
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::TergridGodOfFright,
                    token: false,
                    power: 5,
                    toughness: 7,
                }),
            ]),
        Scenario::new("Flickerform returns a double-faced Aura with the creature")
            .interaction(&[Card::GlasswingGrace])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::GrizzlyBears,
                ],
            )
            .hand(P0, &[Card::Flickerform, Card::GlasswingGrace])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::Flickerform),
                Action::cast(P0, Card::GlasswingGrace),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::activate(P0, Card::Flickerform, 1),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Grizzly Bears"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Grizzly Bears"),
                    count: 0,
                }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::Upkeep,
                },
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some("Flickerform"),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(1),
                        types: vellum_card::Types(8),
                        subtypes: vellum_card::Subtypes([
                            8_796_093_022_208,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(0),
                        damage: 0,
                        attached_to: Some(SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some("Grizzly Bears"),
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
                        name: Some("Glasswing Grace"),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(5),
                        types: vellum_card::Types(8),
                        subtypes: vellum_card::Subtypes([
                            8_796_093_022_208,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(0),
                        damage: 0,
                        attached_to: Some(SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some("Grizzly Bears"),
                            index: 0,
                        }),
                        enchanted_player: None,
                        pt: None,
                    },
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::GrizzlyBears,
                    token: false,
                    power: 4,
                    toughness: 4,
                }),
            ]),
        Scenario::new("Flickerform exiling three permanents draws once for Ketramose")
            .interaction(&[Card::KetramoseTheNewDawn, Card::HolyStrength])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::KetramoseTheNewDawn,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::GrizzlyBears,
                ],
            )
            .hand(P0, &[Card::Flickerform, Card::HolyStrength])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::Flickerform),
                Action::choose(P0, DecisionKind::Target, Card::GrizzlyBears),
                Action::cast(P0, Card::HolyStrength),
                Action::choose(P0, DecisionKind::Target, Card::GrizzlyBears),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::activate(P0, Card::Flickerform, 1),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Grizzly Bears"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Grizzly Bears"),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Flickerform"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Flickerform"),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Holy Strength"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Holy Strength"),
                    count: 0,
                }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::Upkeep,
                },
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 19,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 1,
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some("Holy Strength"),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(1),
                        types: vellum_card::Types(8),
                        subtypes: vellum_card::Subtypes([
                            8_796_093_022_208,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(0),
                        damage: 0,
                        attached_to: Some(SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some("Grizzly Bears"),
                            index: 0,
                        }),
                        enchanted_player: None,
                        pt: None,
                    },
                }),
            ]),
        // Ruling of July 1, 2013: Copy Enchantment returns attached to the returned creature when
        // it enters as a copy of an Aura, rather than letting its controller pick another host.
        Scenario::new("Flickerform returns Copy Enchantment attached to the returned creature")
            .interaction(&[Card::CopyEnchantment, Card::Pacifism])
            .at(1, P0, TurnStep::PostcombatMain)
            .hand(
                P0,
                &[FORM, Card::Pacifism, Card::Pacifism, Card::CopyEnchantment],
            )
            .battlefield(
                P0,
                &[
                    Prop::Vanilla,
                    Card::GrizzlyBears,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.casts(FORM),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.casts(Card::Pacifism),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.casts(Card::Pacifism),
                ME.targets(Card::GrizzlyBears),
                Resolve,
                ME.casts(Card::CopyEnchantment),
                Resolve,
                ME.picks_up_to(Card::Pacifism),
                ME.picks(Prop::Vanilla),
                ME.activates(FORM, 1),
                Resolve,
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                ME.has(Zone::Exile, FORM, 1),
                ME.has(Zone::Exile, Card::Pacifism, 1),
                ME.has(Zone::Exile, Card::CopyEnchantment, 1),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.picks_up_to(Card::Pacifism),
                ME.controls(Prop::Vanilla, 1),
                ME.controls(FORM, 1),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some("Pacifism"),
                        index: 2,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(1),
                        types: vellum_card::Types(8),
                        subtypes: vellum_card::Subtypes([
                            8_796_093_022_208,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(0),
                        damage: 0,
                        attached_to: Some(SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some("Wetland Sambar"),
                            index: 0,
                        }),
                        enchanted_player: None,
                        pt: None,
                    },
                }),
            ]),
    ];
}
