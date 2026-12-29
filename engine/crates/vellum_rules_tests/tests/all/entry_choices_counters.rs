//! Riot, unleash, ravenous and graft, with test-only cards: the additional counter a creature
//! may enter with, the haste riot gives instead, the X ravenous reads, and the counter graft
//! moves onto a creature entering later.
//!
//! Implements: none. Exercises CR 702.136 (riot), CR 702.98 (unleash), CR 702.156 (ravenous)
//! and CR 702.58 (graft).

use vellum_card::prelude::*;
use vellum_card::{ManaCost, Replacement};

use super::LAND;
use super::cast::{Game, cast};
use super::countdowns::settle;
use crate::facade::card::Purpose;
use crate::facade::replacement::event::{self, Reason};
use crate::facade::state::{TurnStep, ZoneKey};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile, Slot};

const fn creature(power: i8, toughness: i8) -> Face {
    Face {
        types: Types::CREATURE,
        power: Some(power),
        toughness: Some(toughness),
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

static BEAR: CardDef = card("Test Bear", &[creature(2, 2)]);

/// A 2/2 with riot, the shape of Ghor-Clan Wrecker.
static RIOTER: CardDef = card(
    "Test Rioter",
    &[Face {
        abilities: &[Ability::riot()],
        ..creature(2, 2)
    }],
);

/// A 2/3 with unleash, the shape of Dead Reveler.
static UNLEASHED: CardDef = card(
    "Test Unleashed",
    &[Face {
        abilities: &[Ability::UNLEASH[0], Ability::UNLEASH[1]],
        ..creature(2, 3)
    }],
);

/// An {X} 0/0 with ravenous, the shape of Jacked Rabbit.
static RAVENOUS: CardDef = card(
    "Test Ravenous",
    &[Face {
        cost: ManaCost::X,
        abilities: &[Ability::RAVENOUS[0], Ability::RAVENOUS[1]],
        ..creature(0, 0)
    }],
);

/// A 0/0 with graft 2, the shape of Aquastrand Spider.
static GRAFTER: CardDef = card(
    "Test Grafter",
    &[Face {
        abilities: &[Ability::graft(2), Ability::graft_move()],
        ..creature(0, 0)
    }],
);

/// A 1/1 with graft 1, which stays on the battlefield with no counter.
static STURDY_GRAFTER: CardDef = card(
    "Test Sturdy Grafter",
    &[Face {
        abilities: &[Ability::graft(1), Ability::graft_move()],
        ..creature(1, 1)
    }],
);

static ANY_CREATURE: Filter = Filter::Types(Types::CREATURE);

/// A 0/0 with riot that may enter as a copy of any creature.
static RIOT_COPIER: CardDef = card(
    "Test Riot Copier",
    &[Face {
        abilities: &[
            Ability::replacing(&Replacement::enter_as_copy(&ANY_CREATURE, None)),
            Ability::riot(),
        ],
        ..creature(0, 0)
    }],
);

/// An enchantment with "Creatures you control have riot.", the shape of Rhythm of the Wild.
static RIOT_GIVER: CardDef = card(
    "Test Riot Giver",
    &[Face {
        types: Types::ENCHANTMENT,
        has_mana_cost: true,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[ANY_CREATURE, Filter::Whose(&Players::You)])),
            condition: None,
            modifications: &[Modification::grant(0)],
        })],
        grants: &[Ability::riot()],
        ..Face::EMPTY
    }],
);

/// A 2/2 with riot that also enters with a +1/+1 counter of its own.
static COUNTED_RIOTER: CardDef = card(
    "Test Counted Rioter",
    &[Face {
        abilities: &[
            Ability::replacing(&Replacement::enters_with_counters(
                CounterKind::PlusOne,
                &Amount::Fixed(1),
            )),
            Ability::riot(),
        ],
        ..creature(2, 2)
    }],
);

/// Hardened Scales' replacement: that many plus one instead.
static SCALES: CardDef = card(
    "Test Scales",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::replacing(&Replacement::counters_put(
            &ANY_CREATURE,
            Some(CounterKind::PlusOne),
            false,
            Rewrite::Plus(1),
        ))],
        ..Face::EMPTY
    }],
);

/// Twice that many instead.
static DOUBLER: CardDef = card(
    "Test Doubler",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::replacing(&Replacement::counters_put(
            &ANY_CREATURE,
            Some(CounterKind::PlusOne),
            false,
            Rewrite::Multiply(2),
        ))],
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &RIOTER,
    &UNLEASHED,
    &RAVENOUS,
    &GRAFTER,
    &STURDY_GRAFTER,
    &RIOT_COPIER,
    &RIOT_GIVER,
    &COUNTED_RIOTER,
    &SCALES,
    &DOUBLER,
]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (6, "Test Bear"),
    (2, "Test Rioter"),
    (2, "Test Unleashed"),
    (2, "Test Ravenous"),
    (2, "Test Grafter"),
    (1, "Test Sturdy Grafter"),
    (1, "Test Riot Copier"),
    (2, "Test Riot Giver"),
    (1, "Test Counted Rioter"),
    (1, "Test Scales"),
    (1, "Test Doubler"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Casts the card named `name` from `me`'s hand and passes until it resolves or asks.
fn cast_named(g: &mut Game, name: &str) -> Slot {
    let slot = g.give(g.me, name, Zone::Hand);
    g.pick(cast(slot));
    g.pass_both();
    slot
}

/// Passes and orders triggers until a yes or no for `purpose` is asked, which must come before
/// the stack and the waiting triggers are empty.
fn asked(g: &mut Game, purpose: Purpose) {
    loop {
        let d = g.current();
        if d.kind == DecisionKind::YesNo && d.prompt.purpose == purpose {
            return;
        }
        assert!(
            !(d.kind == DecisionKind::Priority
                && g.s.stack().is_empty()
                && g.s.triggers().is_empty()),
            "no {purpose:?} question was asked: {d:?}"
        );
        g.choose(Choice(0));
    }
}

/// Answers the open yes or no for `purpose`, then settles the stack.
fn answer(g: &mut Game, purpose: Purpose, yes: bool) {
    asked(g, purpose);
    g.pick(if yes { Opt::Yes } else { Opt::No });
    settle(g);
}

fn plus_ones(g: &Game, slot: Slot) -> u32 {
    g.s.counters_of(slot, CounterKind::PlusOne).into()
}

fn hasty(g: &mut Game, slot: Slot) -> bool {
    let _ = g.current();
    g.s.derived(slot).keywords.contains(Keywords::HASTE)
}

fn hand_size(g: &Game) -> usize {
    g.s.zone(ZoneKey::Of(g.me, Zone::Hand)).count() as usize
}

fn on_battlefield(g: &Game, slot: Slot) -> bool {
    g.s.object(slot).zone() == Zone::Battlefield
}

/// Makes it the opponent's beginning of combat and plays on, answering with the first answer,
/// until the opponent declares attackers, attacks
/// with `attacker`, and `me` is asked which creatures block. Returns that question's options,
/// or none when no creature of `me`'s could block.
fn blockers_against(g: &mut Game, attacker: Slot) -> Vec<Opt> {
    g.at(g.them, TurnStep::BeginningOfCombat);
    while g.decide().kind != DecisionKind::Attacker {
        g.choose(Choice(0));
    }
    g.pick(Opt::attack(attacker));
    loop {
        let d = g.decide();
        // No creature could block, so the question was never asked.
        if matches!(
            g.s.turn().step(),
            TurnStep::CombatDamage | TurnStep::EndOfCombat | TurnStep::PostcombatMain
        ) {
            return Vec::new();
        }
        if d.kind == DecisionKind::Blocker {
            return (0..d.len())
                .filter_map(|i| d.candidates.option(Choice(i as u16)))
                .collect();
        }
        g.choose(Choice(0));
    }
}

#[test]
fn riot_with_the_counter_has_no_haste() {
    let mut g = game();
    let rioter = cast_named(&mut g, RIOTER.name);
    answer(&mut g, Purpose::Riot, true);
    assert_eq!(plus_ones(&g, rioter), 1);
    assert!(!hasty(&mut g, rioter));
}

#[test]
fn riot_without_the_counter_has_haste_that_outlasts_the_turn() {
    let mut g = game();
    let rioter = cast_named(&mut g, RIOTER.name);
    answer(&mut g, Purpose::Riot, false);
    assert_eq!(plus_ones(&g, rioter), 0);
    assert!(hasty(&mut g, rioter));
    super::countdowns::next_turn(&mut g);
    assert!(hasty(&mut g, rioter), "riot's haste lasts indefinitely");
}

/// A permanent that enters as a copy of a creature without riot has the copied abilities only,
/// so it asks nothing about riot's counter (see CR 707.5 and CR 614.12).
#[test]
fn riot_entering_as_a_copy_of_something_else_asks_nothing() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    cast_named(&mut g, RIOT_COPIER.name);
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::EnterAsCopy, "{d:?}");
    g.pick(Opt::Object(bear));
    let d = g.current();
    assert_ne!(d.prompt.purpose, Purpose::Riot, "{d:?}");
}

/// A creature that will have riot from another permanent's static ability has it as it enters
/// (see CR 614.12), so its controller chooses the counter or haste.
#[test]
fn a_granted_riot_asks_as_the_creature_enters() {
    for counter in [true, false] {
        let mut g = game();
        g.give(g.me, RIOT_GIVER.name, Zone::Battlefield);
        let bear = cast_named(&mut g, BEAR.name);
        answer(&mut g, Purpose::Riot, counter);
        assert_eq!(plus_ones(&g, bear), u32::from(counter));
        assert_eq!(hasty(&mut g, bear), !counter);
    }
}

/// Each instance of riot works separately (see CR 702.136b): one printed and one granted ask
/// twice, and one can give the counter and the other haste.
#[test]
fn a_printed_and_a_granted_riot_ask_twice() {
    let mut g = game();
    g.give(g.me, RIOT_GIVER.name, Zone::Battlefield);
    let rioter = cast_named(&mut g, RIOTER.name);
    asked(&mut g, Purpose::Riot);
    g.pick(Opt::Yes);
    answer(&mut g, Purpose::Riot, false);
    assert_eq!(plus_ones(&g, rioter), 1);
    assert!(hasty(&mut g, rioter));
}

/// Two permanents that grant riot give two instances of it, so both counters can be taken.
#[test]
fn two_granted_riots_ask_twice() {
    let mut g = game();
    g.give(g.me, RIOT_GIVER.name, Zone::Battlefield);
    g.give(g.me, RIOT_GIVER.name, Zone::Battlefield);
    let bear = cast_named(&mut g, BEAR.name);
    asked(&mut g, Purpose::Riot);
    g.pick(Opt::Yes);
    answer(&mut g, Purpose::Riot, true);
    assert_eq!(plus_ones(&g, bear), 2);
    assert!(!hasty(&mut g, bear));
}

/// An opponent's permanent that grants riot to its controller's creatures gives none to mine.
#[test]
fn an_opponents_grant_of_riot_asks_nothing() {
    let mut g = game();
    g.give(g.them, RIOT_GIVER.name, Zone::Battlefield);
    let bear = cast_named(&mut g, BEAR.name);
    settle(&mut g);
    assert_eq!(plus_ones(&g, bear), 0);
    assert!(!hasty(&mut g, bear));
}

/// Entering is one event, so a "plus one" replacement applies once to all the counters of a
/// kind a creature enters with, however many choices gave them (see CR 614.5).
#[test]
fn two_riot_counters_get_one_additional_counter() {
    let mut g = game();
    g.give(g.me, RIOT_GIVER.name, Zone::Battlefield);
    g.give(g.me, SCALES.name, Zone::Battlefield);
    let rioter = cast_named(&mut g, RIOTER.name);
    asked(&mut g, Purpose::Riot);
    g.pick(Opt::Yes);
    answer(&mut g, Purpose::Riot, true);
    assert_eq!(plus_ones(&g, rioter), 3);
}

#[test]
fn its_own_counter_and_riots_get_one_additional_counter() {
    let mut g = game();
    g.give(g.me, SCALES.name, Zone::Battlefield);
    let rioter = cast_named(&mut g, COUNTED_RIOTER.name);
    answer(&mut g, Purpose::Riot, true);
    assert_eq!(plus_ones(&g, rioter), 3);
}

/// With a doubler and an addition, the controller orders them once for the sum (see CR 616.1),
/// after the choices that make up the sum.
#[test]
fn a_doubler_and_an_addition_are_ordered_once_for_the_sum() {
    for (first, total) in [(DOUBLER.name, 5), (SCALES.name, 6)] {
        let mut g = game();
        let doubler = g.give(g.me, DOUBLER.name, Zone::Battlefield);
        let scales = g.give(g.me, SCALES.name, Zone::Battlefield);
        let rioter = cast_named(&mut g, COUNTED_RIOTER.name);
        asked(&mut g, Purpose::Riot);
        g.pick(Opt::Yes);
        let d = g.current();
        assert_eq!(d.prompt.purpose, Purpose::Replace, "{d:?}");
        let pick = if first == DOUBLER.name {
            doubler
        } else {
            scales
        };
        g.pick(Opt::Object(pick));
        let d = g.current();
        assert_ne!(d.prompt.purpose, Purpose::Replace, "asked twice: {d:?}");
        settle(&mut g);
        assert_eq!(plus_ones(&g, rioter), total, "{first} first");
    }
}

#[test]
fn unleash_with_the_counter_cant_block_until_the_counter_is_gone() {
    let mut g = game();
    let unleashed = cast_named(&mut g, UNLEASHED.name);
    answer(&mut g, Purpose::EntryCounter, true);
    assert_eq!(plus_ones(&g, unleashed), 1);
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let options = blockers_against(&mut g, bear);
    assert!(
        !options.contains(&Opt::Block(unleashed)),
        "with a +1/+1 counter it can't block: {options:?}"
    );

    let mut g = game();
    let unleashed = cast_named(&mut g, UNLEASHED.name);
    answer(&mut g, Purpose::EntryCounter, true);
    // The counter is gone, as a -1/-1 counter would annihilate it (CR 704.5q).
    g.s.board()
        .set_counters(unleashed, CounterKind::PlusOne, 0)
        .unwrap();
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let options = blockers_against(&mut g, bear);
    assert!(
        options.contains(&Opt::Block(unleashed)),
        "with no +1/+1 counter it can block: {options:?}"
    );
}

#[test]
fn unleash_without_the_counter_blocks() {
    let mut g = game();
    let unleashed = cast_named(&mut g, UNLEASHED.name);
    answer(&mut g, Purpose::EntryCounter, false);
    assert_eq!(plus_ones(&g, unleashed), 0);
    assert!(!hasty(&mut g, unleashed), "unleash gives nothing otherwise");
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    assert!(blockers_against(&mut g, bear).contains(&Opt::Block(unleashed)));
}

/// Casts the ravenous creature with X `x`, paying with lands, and settles its trigger.
/// Returns its slot and the number of cards drawn.
fn ravenous(x: u64) -> (Game, Slot, usize) {
    let mut g = game();
    for _ in 0..x {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    let hand = hand_size(&g);
    let slot = g.give(g.me, RAVENOUS.name, Zone::Hand);
    g.pick(cast(slot));
    loop {
        let d = g.current();
        if d.kind == DecisionKind::X {
            g.pick(Opt::Number(u8::try_from(x).unwrap()));
            continue;
        }
        if d.kind == DecisionKind::Priority && g.s.stack().is_empty() && g.s.triggers().is_empty() {
            break;
        }
        g.choose(Choice(0));
    }
    let drawn = hand_size(&g) - hand;
    (g, slot, drawn)
}

#[test]
fn ravenous_with_x_four_enters_with_four_counters_and_draws_nothing() {
    let (g, slot, drawn) = ravenous(4);
    assert_eq!(plus_ones(&g, slot), 4);
    assert_eq!(drawn, 0);
}

#[test]
fn ravenous_with_x_five_draws_a_card() {
    let (g, slot, drawn) = ravenous(5);
    assert_eq!(plus_ones(&g, slot), 5);
    assert_eq!(drawn, 1);
}

/// X is 0 for a permanent that was not cast (CR 107.3m), so it gets no counters, dies as a 0/0,
/// and its trigger's "if X is 5 or more" is false.
#[test]
fn ravenous_put_onto_the_battlefield_gets_no_counters_and_draws_nothing() {
    let mut g = game();
    let slot = g.give(g.me, RAVENOUS.name, Zone::Hand);
    let hand = hand_size(&g);
    event::move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        slot,
        Zone::Battlefield,
        Reason::Effect,
    )
    .unwrap();
    let _ = g.decide();
    assert_eq!(plus_ones(&g, slot), 0);
    assert!(!on_battlefield(&g, slot), "a 0/0 dies");
    assert_eq!(hand_size(&g), hand - 1);
}

#[test]
fn graft_moves_a_counter_onto_an_entering_creature() {
    let mut g = game();
    let grafter = cast_named(&mut g, GRAFTER.name);
    assert_eq!(plus_ones(&g, grafter), 2);
    let bear = cast_named(&mut g, BEAR.name);
    answer(&mut g, Purpose::Graft, true);
    assert_eq!(plus_ones(&g, grafter), 1);
    assert_eq!(plus_ones(&g, bear), 1);
}

#[test]
fn graft_triggers_on_an_opponents_creature_and_may_be_declined() {
    let mut g = game();
    let grafter = cast_named(&mut g, GRAFTER.name);
    let theirs = g.give(g.them, BEAR.name, Zone::Hand);
    event::move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        theirs,
        Zone::Battlefield,
        Reason::Effect,
    )
    .unwrap();
    asked(&mut g, Purpose::Graft);
    assert_eq!(g.current().player, g.me, "the graft's controller decides");
    answer(&mut g, Purpose::Graft, false);
    assert_eq!(plus_ones(&g, grafter), 2);
    assert_eq!(plus_ones(&g, theirs), 0);
}

#[test]
fn graft_with_no_counter_left_does_not_trigger() {
    let mut g = game();
    let grafter = cast_named(&mut g, STURDY_GRAFTER.name);
    g.s.board()
        .set_counters(grafter, CounterKind::PlusOne, 0)
        .unwrap();
    let bear = g.give(g.me, BEAR.name, Zone::Hand);
    g.pick(cast(bear));
    g.pass_both();
    let d = g.current();
    assert_ne!(d.prompt.purpose, Purpose::Graft, "{d:?}");
    assert!(g.s.triggers().is_empty() && g.s.stack().is_empty());
}

#[test]
fn graft_moving_the_last_counter_leaves_a_zero_zero_that_dies() {
    let mut g = game();
    let grafter = cast_named(&mut g, GRAFTER.name);
    g.s.board()
        .set_counters(grafter, CounterKind::PlusOne, 1)
        .unwrap();
    let bear = cast_named(&mut g, BEAR.name);
    answer(&mut g, Purpose::Graft, true);
    let _ = g.decide();
    assert!(!on_battlefield(&g, grafter), "the 0/0 dies");
    assert_eq!(plus_ones(&g, bear), 1);
}

#[test]
fn enter_tapped_for_counters_gives_counters_even_with_another_tapped_effect() {
    use vellum_card::effect::build::{hand_of, onto_battlefield, put_onto_battlefield};
    use vellum_card::{Filter, Replacement};

    static RAD_LAND: CardDef = vellum_card::card(
        "Test Rad Land",
        &[Face {
            types: Types::LAND,
            abilities: &[Ability::replacing(
                &Replacement::enters_tapped_for_counters(CounterKind::Rad, 2),
            )],
            ..Face::EMPTY
        }],
    );
    static PUT_TAPPED: CardDef = vellum_card::card(
        "Test Put Land Tapped",
        &[Face {
            types: Types::SORCERY,
            abilities: &[
                Ability::spell().effect(&put_onto_battlefield(&vellum_card::PutOnto {
                    tapped: true,
                    ..onto_battlefield(hand_of(&vellum_card::Players::You))
                })),
            ],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
    );
    static OTHER_TAPPED: CardDef = vellum_card::card(
        "Test Lands Enter Tapped",
        &[Face {
            types: Types::ENCHANTMENT,
            abilities: &[Ability::replacing(&Replacement {
                replaces: vellum_card::Replaced::Enters {
                    objects: &Filter::Types(Types::LAND),
                    not_cast: false,
                },
                rewrite: vellum_card::Rewrite::EntersTapped,
            })],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
    );
    static TABLE: CardTable = CardTable::new(&[&LAND, &RAD_LAND, &PUT_TAPPED, &OTHER_TAPPED]);
    const LIST: &Decklist = &[
        (30, LAND.name),
        (4, RAD_LAND.name),
        (4, PUT_TAPPED.name),
        (4, OTHER_TAPPED.name),
    ];

    // Even when put onto the battlefield tapped by another effect, Yes still gives two rad counters.
    let mut g = Game::with(&TABLE, LIST, Profile::EXACT);
    let rad_land = g.give(g.me, RAD_LAND.name, Zone::Hand);
    let put = g.give(g.me, PUT_TAPPED.name, Zone::Hand);
    g.pick(cast(put));
    answer(&mut g, Purpose::EntryCounter, true);
    assert!(on_battlefield(&g, rad_land));
    assert!(g.s.object(rad_land).is_tapped());
    assert_eq!(u64::from(g.s.player_counters_of(g.me, CounterKind::Rad)), 2);

    // Declining when another effect says lands enter tapped still enters tapped with 0 counters.
    let mut g = Game::with(&TABLE, LIST, Profile::EXACT);
    g.give(g.me, OTHER_TAPPED.name, Zone::Battlefield);
    let rad_land = g.give(g.me, RAD_LAND.name, Zone::Hand);
    g.pick(Opt::PlayLand(rad_land));
    answer(&mut g, Purpose::EntryCounter, false);
    assert!(on_battlefield(&g, rad_land));
    assert!(g.s.object(rad_land).is_tapped());
    assert_eq!(u64::from(g.s.player_counters_of(g.me, CounterKind::Rad)), 0);
}
