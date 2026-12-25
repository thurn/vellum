//! Zone-based restrictions on casting, playing and battlefield entry.

use vellum_card::effect::build::{onto_battlefield_under, put_onto_battlefield, target, you};
use vellum_card::{
    Amount, CounterKind, Governed, ObjectAbility, PutOnto, RuleChange, TargetSpec, When, ZoneSet,
};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::{
    Ability, CardDef, CastingOption, Castings, Face, FaceIx, ManaCost, Players, Types,
};
use crate::facade::decision::Refusal;
use crate::facade::engine::refusal;
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{self, Reason, Sink};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Observation, Opt, Profile};

const ZONES: ZoneSet = ZoneSet::GRAVEYARD.union(ZoneSet::of(Zone::Library));

pub(super) static LOCK: CardDef = vellum_card::card(
    "Test Zone Lock",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::EachPlayer,
                what: Governed::CastFromZone {
                    zones: ZONES,
                    spells: Filter::Any,
                },
                when: When::Never,
            }),
            Ability::rule_change(&RuleChange {
                players: Players::EachPlayer,
                what: Governed::EnterFromZone {
                    objects: Filter::Types(Types::CREATURE),
                    from: ZONES,
                },
                when: When::Never,
            }),
        ])],
);

static FLASHBACK: CardDef = vellum_card::card(
    "Test Zone Flashback",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::generic(1),
        casting: &[CastingOption::Flashback {
            cost: ManaCost::generic(1),
            parts: &[],
        }],
        abilities: &[Ability::spell()],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static ESCAPE: CardDef = vellum_card::card(
    "Test Zone Escape",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::generic(1),
        casting: &[CastingOption::Escape {
            cost: ManaCost::generic(1),
            parts: &[],
        }],
        abilities: &[Ability::spell(), Ability::escape()],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static LAND_CREATURE: CardDef = vellum_card::card(
    "Test Land Creature",
    &[Face {
        types: Types::LAND.union(Types::CREATURE),
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static ENCHANTMENT: CardDef = vellum_card::card(
    "Test Zone Enchantment",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)],
);

static PERSIST: CardDef = vellum_card::card(
    "Test Persist",
    &[Face::EMPTY
        .types(Types::SORCERY)
        .cost(ManaCost::generic(1))
        .abilities(&[Ability::spell()
            .target(&TargetSpec::graveyard_card(Filter::Types(Types::CREATURE)))
            .effect(&put_onto_battlefield(&PutOnto {
                counters: &[(CounterKind::MinusOne, Amount::Fixed(1))],
                ..onto_battlefield_under(target(), you())
            }))])],
);

static GRAVEYARD_LANDS: CardDef = vellum_card::card(
    "Test Graveyard Land Permission",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Graveyard),
            when: When::AsUsual,
        })])],
);

/// "[Players] can't play cards from [zones]", as Memory Vessel says of hands.
macro_rules! barred {
    ($name:literal, $players:expr, $zones:expr) => {
        vellum_card::card(
            $name,
            &[Face::EMPTY
                .cost(vellum_card::ManaCost::NONE)
                .types(Types::ARTIFACT)
                .abilities(&[Ability::rule_change(&RuleChange {
                    players: $players,
                    what: Governed::PlayFromZone { zones: $zones },
                    when: When::Never,
                })])],
        )
    };
}

static NO_HANDS: CardDef = barred!("Test No Hands", Players::EachPlayer, ZoneSet::HAND);
static NOT_THEIR_HANDS: CardDef =
    barred!("Test Not Their Hands", Players::EachOpponent, ZoneSet::HAND);
static NO_GRAVEYARDS: CardDef = barred!(
    "Test No Graveyards",
    Players::EachPlayer,
    ZoneSet::GRAVEYARD
);

/// A land with cycling {1}.
static CYCLING_LAND: CardDef = vellum_card::card(
    "Test Zone Cycling Land",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::cycling(ManaCost::generic(1))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &LOCK,
    &NO_HANDS,
    &NOT_THEIR_HANDS,
    &NO_GRAVEYARDS,
    &CYCLING_LAND,
    &FLASHBACK,
    &ESCAPE,
    &LAND_CREATURE,
    &ENCHANTMENT,
    &PERSIST,
    &GRAVEYARD_LANDS,
]);

const DECK: &Decklist = &[
    (30, LAND.name),
    (4, LOCK.name),
    (1, NO_HANDS.name),
    (1, NOT_THEIR_HANDS.name),
    (1, NO_GRAVEYARDS.name),
    (2, CYCLING_LAND.name),
    (2, FLASHBACK.name),
    (2, ESCAPE.name),
    (4, LAND_CREATURE.name),
    (4, ENCHANTMENT.name),
    (1, PERSIST.name),
    (1, GRAVEYARD_LANDS.name),
];

#[test]
fn graveyard_permissions_cannot_override_a_cast_prohibition() {
    for blocked in [false, true] {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        if blocked {
            g.give(g.them, LOCK.name, Zone::Battlefield);
        }
        g.give(g.me, LAND.name, Zone::Battlefield);
        let flashback = g.give(g.me, FLASHBACK.name, Zone::Graveyard);
        let escape = g.give(g.me, ESCAPE.name, Zone::Graveyard);
        let decision = g.current();
        let offered = crate::facade::casting::castable_from_graveyard(&g.s, &g.t, g.me);
        for slot in [flashback, escape] {
            assert_eq!(offered.contains(slot), !blocked);
            let cast = Opt::Cast {
                slot,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            };
            assert_eq!(index_of(&decision, cast).is_some(), !blocked);
        }
    }
}

#[test]
fn a_prohibited_entry_leaves_the_card_in_its_original_zone() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.them, LOCK.name, Zone::Battlefield);
    let _ = g.current();
    for (name, from, expected) in [
        (LAND_CREATURE.name, Zone::Library, Zone::Library),
        (LAND_CREATURE.name, Zone::Graveyard, Zone::Graveyard),
        (LAND_CREATURE.name, Zone::Hand, Zone::Battlefield),
        (LAND_CREATURE.name, Zone::Exile, Zone::Battlefield),
        (LAND.name, Zone::Library, Zone::Battlefield),
        (LOCK.name, Zone::Graveyard, Zone::Battlefield),
        (ENCHANTMENT.name, Zone::Graveyard, Zone::Battlefield),
    ] {
        let slot = if from == Zone::Library {
            g.on_top(g.me, name)
        } else {
            g.give(g.me, name, from)
        };
        let before = g.s.object_ref(slot);
        let mut events = Sink::recording();
        event::move_one(
            &mut g.s,
            &g.t,
            &mut events,
            slot,
            Zone::Battlefield,
            Reason::Effect,
        )
        .unwrap();
        assert_eq!(g.s.object(slot).zone(), expected);
        if expected == from {
            assert_eq!(g.s.object_ref(slot), before);
            assert!(events.events().is_empty());
        }
    }
}

#[test]
fn a_prohibited_return_with_a_counter_leaves_the_target_untouched() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.them, LOCK.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Battlefield);
    let creature = g.give(g.me, LAND_CREATURE.name, Zone::Graveyard);
    let before = g.s.object_ref(creature);
    let spell = g.give(g.me, PERSIST.name, Zone::Hand);

    g.pick(cast(spell));
    g.pass_both();

    assert!(g.s.stack().is_empty());
    assert_eq!(g.s.object(creature).zone(), Zone::Graveyard);
    assert_eq!(g.s.object_ref(creature), before);
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
}

#[test]
fn a_graveyard_land_play_is_subject_to_entry_prohibitions() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.them, LOCK.name, Zone::Battlefield);
    g.give(g.me, GRAVEYARD_LANDS.name, Zone::Battlefield);
    let land = g.give(g.me, LAND.name, Zone::Graveyard);
    let creature = g.give(g.me, LAND_CREATURE.name, Zone::Graveyard);

    let decision = g.current();
    let visible = crate::facade::casting::castable_from_graveyard(&g.s, &g.t, g.me);
    assert!(index_of(&decision, Opt::PlayLand(land)).is_some());
    assert!(index_of(&decision, Opt::PlayLand(creature)).is_none());
    assert!(visible.contains(land));
    assert!(!visible.contains(creature));

    g.pick(Opt::PlayLand(land));
    assert_eq!(g.s.object(land).zone(), Zone::Battlefield);
    assert_eq!(g.s.object(creature).zone(), Zone::Graveyard);
}

/// Whether I am offered playing `slot` as a land.
fn offers_land(g: &mut Game, slot: Slot) -> bool {
    index_of(&g.current(), Opt::PlayLand(slot)).is_some()
}

/// To play a card is to play it as a land or to cast it as a spell ([CR 701.18b]), so neither is
/// offered from a hand, and the reason is the one a prohibited spell gives. Cards of a graveyard
/// that something lets a player play are offered, and so is cycling, which plays no card.
///
/// [CR 701.18b]: https://yawgatog.com/resources/magic-rules/#R70118b
#[test]
fn cards_that_cant_be_played_from_a_hand_are_playable_elsewhere() {
    for barred in [false, true] {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        if barred {
            g.give(g.them, NO_HANDS.name, Zone::Battlefield);
        }
        g.give(g.me, GRAVEYARD_LANDS.name, Zone::Battlefield);
        g.give(g.me, LAND.name, Zone::Battlefield);
        let land = g.give(g.me, LAND.name, Zone::Hand);
        let spell = g.give(g.me, ENCHANTMENT.name, Zone::Hand);
        let cycler = g.give(g.me, CYCLING_LAND.name, Zone::Hand);
        let buried = g.give(g.me, LAND.name, Zone::Graveyard);
        let flashback = g.give(g.me, FLASHBACK.name, Zone::Graveyard);

        assert_eq!(offers_land(&mut g, land), !barred);
        assert_eq!(offers_land(&mut g, cycler), !barred);
        assert_eq!(g.offers_cast(spell), !barred);
        assert!(offers_land(&mut g, buried));
        assert!(g.offers_cast(flashback));
        let cycle = Opt::Activate {
            slot: cycler,
            ability: ObjectAbility::own(0),
        };
        assert!(index_of(&g.current(), cycle).is_some());
        let reason = barred.then_some(Refusal::Timing { by: None });
        for slot in [land, spell] {
            assert_eq!(refusal(Observation::new(&g.s, g.me), &g.t, slot), reason);
        }

        // The land from the graveyard is the land play of the turn.
        g.pick(Opt::PlayLand(buried));
        assert_eq!(g.s.object(buried).zone(), Zone::Battlefield);
        assert!(!offers_land(&mut g, land));
    }
}

/// A prohibition for opponents leaves its controller's hand alone.
#[test]
fn only_the_players_it_names_cant_play_cards_from_their_hands() {
    for mine in [false, true] {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let controller = if mine { g.me } else { g.them };
        g.give(controller, NOT_THEIR_HANDS.name, Zone::Battlefield);
        let land = g.give(g.me, LAND.name, Zone::Hand);
        let spell = g.give(g.me, ENCHANTMENT.name, Zone::Hand);
        assert_eq!(offers_land(&mut g, land), mine);
        assert_eq!(g.offers_cast(spell), mine);
    }
}

/// "The 'can't' effect takes precedence" ([CR 101.2]) over what lets a player play a land from
/// their graveyard, and a hand is no graveyard.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
#[test]
fn a_permission_to_play_lands_loses_to_a_zone_no_card_is_played_from() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.them, NO_GRAVEYARDS.name, Zone::Battlefield);
    g.give(g.me, GRAVEYARD_LANDS.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Battlefield);
    let buried = g.give(g.me, LAND.name, Zone::Graveyard);
    let flashback = g.give(g.me, FLASHBACK.name, Zone::Graveyard);
    let land = g.give(g.me, LAND.name, Zone::Hand);
    assert!(!offers_land(&mut g, buried));
    assert!(!g.offers_cast(flashback));
    assert!(offers_land(&mut g, land));
    let visible = crate::facade::casting::castable_from_graveyard(&g.s, &g.t, g.me);
    assert!(!visible.contains(buried) && !visible.contains(flashback));
}
