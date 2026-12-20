// Generated from the card store by `just card header`: notes go below the end marker.
//! Aang's Iceberg {2}{W}
//! Enchantment
//!
//! Flash
//! When this enchantment enters, exile up to one other target nonland permanent until this
//! enchantment leaves the battlefield.
//! Waterbend {3}: Sacrifice this enchantment. If you do, scry 2. (While paying a waterbend cost,
//! you can tap your artifacts and creatures to help. Each one pays for {1}.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AangsIceberg
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&exile_until_this_leaves(target()))
            .target(&TargetSpec::permanent(nonland()).optional().other()),
        Ability::activated(Cost::of(ManaCost::generic(3), &[CostPart::waterbend(3)])).effect(
            &sequence(&[sacrifice(this()), if_then(if_you_do(), &scry(you(), 2))]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::TREASURE_TOKEN;

    const ICEBERG: &str = Card::AangsIceberg;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("exiles a permanent until it leaves; waterbend taps a creature to pay")
            .at(2, P1, TurnStep::End)
            .hand(P0, &[ICEBERG])
            .battlefield(P0, &[Card::Plains, Card::Plains, Card::Plains, Prop::Flier])
            .permanents(
                P1,
                &[Permanent::new(Prop::Planeswalker).counters(CounterKind::Loyalty, 5)],
            )
            .library(
                P0,
                &[Card::Island, Prop::Artifact, Card::Plains, Card::Island],
            )
            .library(P1, &[Card::Plains])
            .actions(&[
                // Flash: at the end of the opponent's turn, exiling their planeswalker rather
                // than the Iceberg's own controller's creature.
                ME.casts(ICEBERG),
                Resolve,
                ME.target_count(1),
                ME.targets(Prop::Planeswalker),
                Resolve,
                THEM.has(Zone::Exile, Prop::Planeswalker, 1),
                // Its controller's turn: three Plains untapped and a creature, for waterbend {3}.
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(ICEBERG, 1), // Waterbend {3}
                // CR 701.67a: the creature taps for one generic mana; two Plains pay the rest.
                ME.chooses(DecisionKind::ManaPayment, Prop::Flier),
                ME.tapped(Card::Plains, 2),
                ME.tapped(Prop::Flier, 1),
                // Scry 2 over the artifact and Plains: the artifact to the bottom, Plains stays
                // on top.
                ME.picks_up_to(Prop::Artifact),
                ME.done_picking(),
                ME.library_top(&[Card::Plains, Card::Island, Prop::Artifact]),
                // Sacrificed, so the planeswalker returns under its owner's control
                // (CR 610.3c): a new object, with its printed loyalty.
                ME.has(Zone::Graveyard, ICEBERG, 1),
                THEM.has_loyalty(Prop::Planeswalker, 3),
            ]),
        Scenario::new("waterbend taps a creature and an artifact; scry reorders the top")
            .battlefield(P0, &[ICEBERG, Card::Plains, Prop::Flier, Prop::Artifact])
            .library(P0, &[Card::Island, Card::Plains])
            .library(P1, &[Card::Plains])
            .actions(&[
                ME.activates(ICEBERG, 1), // Waterbend {3}
                // One Plains can't pay {3} alone: no paying the rest with mana yet.
                ME.deciding(DecisionKind::ManaPayment, 2),
                ME.chooses(DecisionKind::ManaPayment, Prop::Artifact),
                // Then the creature is the only way left to pay one more, and the Plains pays
                // the last.
                ME.tapped(Prop::Flier, 1),
                ME.tapped(Card::Plains, 1),
                // Nothing to the bottom; the Plains on top of the Island.
                ME.done_picking(),
                ME.picks(Card::Plains),
                ME.library_top(&[Card::Plains, Card::Island]),
            ]),
        Scenario::new("waterbend uses mana sources without sacrificing them")
            .interaction(&[
                Card::ManaCrypt,
                Card::JaceVrynsProdigy,
                Card::CurrencyConverter,
            ])
            .battlefield(
                P0,
                &[
                    ICEBERG,
                    Card::Plains,
                    Card::ManaCrypt,
                    Card::JaceVrynsProdigy,
                    Card::CurrencyConverter,
                ],
            )
            .hand(P0, &[Card::Plains])
            .library(P0, &[Card::Island, Card::Plains, Card::Island])
            .library(P1, &[Card::Plains])
            .actions(&[
                // Jace and the Converter create the Treasure while tapping themselves.
                ME.activates(Card::JaceVrynsProdigy, 0), // {T}: draw, then discard
                Resolve,
                ME.picks(Card::Plains),
                Resolve,
                ME.yes(),
                ME.activates(Card::CurrencyConverter, 2), // {T}: put an exiled card into a graveyard
                Resolve,
                ME.activates(ICEBERG, 1), // Waterbend {3}
                // A Treasure tapped to waterbend does not activate its own mana ability or
                // sacrifice itself (CR 701.67a and CR 111.10a).
                ME.chooses(DecisionKind::ManaPayment, TREASURE_TOKEN),
                ME.chooses(DecisionKind::ManaPayment, Card::ManaCrypt),
                ME.picks_up_to(Card::Island),
                ME.done_picking(),
                ME.tapped(TREASURE_TOKEN, 1),
                ME.tapped(Card::ManaCrypt, 1),
            ]),
        Scenario::new("Power Artifact reduces waterbend to one tap on an artifact Iceberg")
            .interaction(&[Card::LiquimetalCoating, Card::PowerArtifact])
            .battlefield(
                P0,
                &[
                    ICEBERG,
                    Card::LiquimetalCoating,
                    Card::Island,
                    Card::Island,
                    Prop::Flier,
                    Prop::Vanilla,
                ],
            )
            .hand(P0, &[Card::PowerArtifact])
            .library(P0, &[Card::Island, Card::Forest])
            .actions(&[
                ME.activates(Card::LiquimetalCoating, 0),
                ME.targets(ICEBERG),
                Resolve,
                ME.casts(Card::PowerArtifact),
                ME.targets(ICEBERG),
                Resolve,
                ME.activates(ICEBERG, 1),
                ME.chooses(DecisionKind::ManaPayment, Prop::Flier),
                ME.tapped(Prop::Flier, 1),
                ME.tapped(Prop::Vanilla, 0),
                ME.tapped(ICEBERG, 0),
                Resolve,
                ME.picks_up_to(Card::Island),
                ME.done_picking(),
                ME.has(Zone::Graveyard, ICEBERG, 1),
            ]),
        Scenario::new("The returning Aura can enchant an opposing creature with hexproof")
            .interaction(&[Card::HolyStrength, Card::SlipperyBogle])
            .hand(P0, &[Card::HolyStrength, ICEBERG])
            .battlefield(P0, &[Card::Plains; 7])
            .permanents(P0, &[Permanent::new(Prop::Vanilla)])
            .battlefield(P1, &[Card::SlipperyBogle])
            .library(P0, &[Card::Island, Card::Forest])
            .actions(&[
                ME.casts(Card::HolyStrength),
                Resolve,
                ME.casts(ICEBERG),
                Resolve,
                ME.target_count(1),
                ME.targets(Card::HolyStrength),
                Resolve,
                ME.has(Zone::Exile, Card::HolyStrength, 1),
                ME.activates(ICEBERG, 1),
                ME.chooses(DecisionKind::ManaPayment, Prop::Vanilla),
                ME.picks(Card::SlipperyBogle),
                ME.picks_up_to(Card::Island),
                ME.done_picking(),
                THEM.pt(Card::SlipperyBogle, 2, 3),
                ME.pt(Prop::Vanilla, 2, 1),
            ]),
        Scenario::new("Destroying the Iceberg in response to waterbend prevents the scry")
            .interaction(&[Card::Naturalize])
            .battlefield(P0, &[ICEBERG, Card::Plains, Card::Plains, Card::Plains])
            .battlefield(P1, &[Card::Forest, Card::Forest])
            .hand(P1, &[Card::Naturalize])
            .library(P0, &[Card::Forest, Card::Island])
            .actions(&[
                ME.activates(ICEBERG, 1),
                ME.controls(ICEBERG, 1),
                THEM.casts(Card::Naturalize),
                Resolve,
                stack(0),
                ME.library_top(&[Card::Forest, Card::Island]),
            ]),
        Scenario::new("Sacrificing the Iceberg before its enters trigger resolves prevents exile")
            .battlefield(P0, &[Card::Plains; 6])
            .hand(P0, &[ICEBERG])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P0, &[Card::Island, Card::Forest])
            .actions(&[
                ME.casts(ICEBERG),
                Resolve,
                ME.target_count(1),
                ME.activates(ICEBERG, 1),
                Resolve,
                ME.picks_up_to(Card::Island),
                ME.done_picking(),
                ME.has(Zone::Graveyard, ICEBERG, 1),
                Resolve,
                THEM.controls(Prop::Vanilla, 1),
                THEM.has_cards(Zone::Exile, 0),
            ]),
        Scenario::new("A creature that just entered can pay for waterbend")
            .battlefield(P0, &[ICEBERG, Card::Plains, Card::Plains])
            .permanents(P0, &[Permanent::new(Prop::Vanilla).sick()])
            .library(P0, &[Card::Island, Card::Forest])
            .actions(&[
                ME.activates(ICEBERG, 1),
                ME.tapped(Prop::Vanilla, 1),
                ME.picks_up_to(Card::Island),
                ME.done_picking(),
                ME.library_top(&[Card::Forest, Card::Island]),
            ]),
        Scenario::new("Mana Crypt cannot both produce two mana and tap for waterbend")
            .interaction(&[Card::ManaCrypt])
            .battlefield(P0, &[ICEBERG, Card::ManaCrypt])
            .hand(P0, &[Card::Plains])
            .actions(&[
                ME.can_activate(ICEBERG, false),
                ME.plays(Card::Plains),
                ME.can_activate(ICEBERG, true),
            ]),
        Scenario::new("A Treasure exiled by the Iceberg cannot return")
            .interaction(&[Card::CurrencyConverter])
            .hand(P0, &[ICEBERG])
            .battlefield(P0, &[Card::Plains; 6])
            .hand(P1, &[Card::CurrencyConverter])
            .permanents(P1, &[Permanent::token(TREASURE_TOKEN)])
            .library(P0, &[Card::Island, Card::Forest])
            .actions(&[
                ME.casts(ICEBERG),
                Resolve,
                ME.target_count(1),
                Resolve,
                THEM.has_cards(Zone::Exile, 0),
                THEM.controls(TREASURE_TOKEN, 0),
                ME.activates(ICEBERG, 1),
                ME.picks_up_to(Card::Island),
                ME.done_picking(),
                ME.has(Zone::Graveyard, ICEBERG, 1),
                THEM.controls(TREASURE_TOKEN, 0),
            ]),
        Scenario::new("An exiled creature leaves its Aura in the graveyard and Equipment in play")
            .interaction(&[Card::HolyStrength])
            .hand(P0, &[ICEBERG, Card::HolyStrength])
            .battlefield(P0, &[Card::Plains; 8])
            .permanents(
                P0,
                &[
                    Permanent::new(Prop::Vanilla).counters(CounterKind::PlusOne, 1),
                    Permanent::new(Prop::Equipment),
                ],
            )
            .library(P0, &[Card::Island, Card::Forest])
            .actions(&[
                ME.activates(Prop::Equipment, 1),
                Resolve,
                ME.casts(Card::HolyStrength),
                Resolve,
                ME.pt(Prop::Vanilla, 5, 5),
                ME.casts(ICEBERG),
                Resolve,
                ME.target_count(1),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Card::HolyStrength, 1),
                ME.activates(ICEBERG, 1),
                ME.chooses(DecisionKind::ManaPayment, Prop::Equipment),
                ME.picks_up_to(Card::Island),
                ME.done_picking(),
                ME.controls(Prop::Equipment, 1),
                ME.pt(Prop::Vanilla, 2, 1),
            ]),
        Scenario::new("An exiled Aura stays in exile when its only creature is gone")
            .interaction(&[Card::HolyStrength, Card::Unsummon])
            .hand(P0, &[Card::HolyStrength, ICEBERG])
            .battlefield(P0, &[Card::Plains; 7])
            .battlefield(P1, &[Prop::Vanilla, Card::Island])
            .hand(P1, &[Card::Unsummon])
            .library(P0, &[Card::Island, Card::Forest])
            .actions(&[
                ME.casts(Card::HolyStrength),
                Resolve,
                ME.casts(ICEBERG),
                Resolve,
                ME.target_count(1),
                ME.targets(Card::HolyStrength),
                Resolve,
                ME.activates(ICEBERG, 1),
                THEM.casts(Card::Unsummon),
                Resolve,
                Resolve,
                ME.picks_up_to(Card::Island),
                ME.done_picking(),
                ME.has(Zone::Graveyard, ICEBERG, 1),
                ME.has(Zone::Exile, Card::HolyStrength, 1),
            ]),
    ];
}
