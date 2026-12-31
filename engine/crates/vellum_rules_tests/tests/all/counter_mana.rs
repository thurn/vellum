//! Mana abilities whose cost removes a counter from their source, with or without {T}: "{T},
//! Remove a mining counter from this land: Add one mana of any color." and "Remove a charge
//! counter from this artifact: Add one mana of any color." The source makes mana only while it
//! has such a counter, and without {T} once for each. The mana solver and the reference payer,
//! which plays every sequence of mana abilities, must agree on each.
//!
//! And what triggers as mana from a permanent of some subtype pays for a spell or an ability
//! (`ManaEvent::PaidFromSubtype`).

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::bitboard::Bitboard;
use crate::facade::ids::Slot;
use crate::facade::mana::{self, Paying};
use crate::facade::replacement::event::Sink;
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Payment, Profile, reference};
use vellum_card::effect::build::{
    add_mana, gain_life, if_then, permanents, sacrifice, sequence, you, yours,
};
use vellum_card::{
    Ability, AbilityIx, Amount, CardDef, Comparison, Condition, Cost, CostPart, CounterKind, Face,
    Filter, ManaColor, ManaCost, ManaSet, ObjectAbility, Objects, PaidAmount, Players, Purpose,
    Subtype, Subtypes, Term, Trigger, Types, Zone,
};

static NO_MINING_COUNTERS: Condition = Condition::Compare(
    Amount::Counters(Objects::This, CounterKind::Mining),
    Comparison::AtMost,
    Amount::Fixed(0),
);

/// "{T}, Remove a mining counter from this land: Add one mana of any color. If there are no
/// mining counters on this land, sacrifice it."
static MINE: CardDef = vellum_card::definition::card(
    "Test Mine",
    &[Face {
        types: Types::LAND,
        abilities: &[Ability::mana_then(
            Cost::of_parts(&[CostPart::TAP, CostPart::remove(CounterKind::Mining)]),
            &sequence(&[
                add_mana(you(), ManaSet::any_color(1)),
                if_then(NO_MINING_COUNTERS, &sacrifice(Objects::This)),
            ]),
        )],
        ..Face::EMPTY
    }],
);

/// "Remove a charge counter from this artifact: Add one mana of any color."
pub(super) static PRISM: CardDef = vellum_card::definition::card(
    "Test Prism",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::remove(CounterKind::Charge)]),
            ManaSet::any_color(1),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static TWO: CardDef = vellum_card::definition::card(
    "Test Two",
    &[Face {
        types: Types::SORCERY,
        cost: vellum_card::mana("{2}"),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

fn game(payment: Payment) -> Game {
    static CARDS: CardTable = CardTable::new(&[&LAND, &MINE, &PRISM, &TWO]);
    let deck = &[
        (30, LAND.name),
        (4, MINE.name),
        (4, PRISM.name),
        (2, TWO.name),
    ];
    Game::with(
        &CARDS,
        deck,
        Profile {
            payment,
            ..Profile::EXACT
        },
    )
}

/// Puts `name` onto the battlefield under the player's control with `n` counters of `kind`.
fn with_counters(g: &mut Game, name: &str, kind: CounterKind, n: u8) -> Slot {
    let slot = g.give(g.me, name, Zone::Battlefield);
    g.s.board().set_counters(slot, kind, n).unwrap();
    slot
}

fn generic(n: u8) -> ManaCost {
    ManaCost::new(n, [0; 6])
}

/// Whether the solver finds a plan for `cost`, having checked that the reference payer agrees.
fn payable(g: &mut Game, cost: ManaCost) -> bool {
    g.current();
    let plans = mana::plans(
        &g.s,
        &g.t,
        &mut Sink::off(),
        g.me,
        cost,
        Bitboard::EMPTY,
        false,
        Paying::NOTHING,
    )
    .unwrap();
    let found = !plans.is_empty();
    assert_eq!(
        reference::reference_sequences(&g.s, &g.t, g.me, cost),
        Some(found),
        "{cost:?}"
    );
    found
}

#[test]
fn one_activation_of_the_mine_and_a_land_pay_for_a_two_mana_spell() {
    for payment in [Payment::KeepMostPayable, Payment::Greedy] {
        let mut g = game(payment);
        let mine = with_counters(&mut g, MINE.name, CounterKind::Mining, 3);
        let land = g.give(g.me, LAND.name, Zone::Battlefield);
        assert!(payable(&mut g, generic(2)), "{payment:?}");
        assert!(!payable(&mut g, generic(3)), "{payment:?}");
        let spell = g.give(g.me, TWO.name, Zone::Hand);
        g.pick(cast(spell));
        assert_eq!(g.s.object(spell).zone(), Zone::Stack, "{payment:?}");
        assert!(g.s.object(mine).is_tapped(), "{payment:?}");
        assert!(g.s.object(land).is_tapped(), "{payment:?}");
        assert_eq!(g.s.counters_of(mine, CounterKind::Mining), 2, "{payment:?}");
        assert_eq!(g.s.object(mine).zone(), Zone::Battlefield, "{payment:?}");
        assert_eq!(g.s.player(g.me).mana().amounts(), [0; 6], "{payment:?}");
    }
}

#[test]
fn removing_the_last_mining_counter_sacrifices_the_mine() {
    let mut g = game(Payment::KeepMostPayable);
    let mine = with_counters(&mut g, MINE.name, CounterKind::Mining, 1);
    g.give(g.me, LAND.name, Zone::Battlefield);
    let spell = g.give(g.me, TWO.name, Zone::Hand);
    g.pick(cast(spell));
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert_eq!(g.s.object(mine).zone(), Zone::Graveyard);
}

/// A source without the counter its cost removes makes no mana (see CR 118.3).
#[test]
fn a_source_with_no_counters_makes_no_mana() {
    let mut g = game(Payment::KeepMostPayable);
    g.give(g.me, MINE.name, Zone::Battlefield);
    g.give(g.me, PRISM.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Battlefield);
    assert!(payable(&mut g, generic(1)));
    assert!(!payable(&mut g, generic(2)));
}

/// Without {T}, the ability can be activated once for each counter, in one payment.
#[test]
fn a_source_without_a_tap_cost_makes_mana_once_for_each_counter() {
    let mut g = game(Payment::KeepMostPayable);
    let prism = with_counters(&mut g, PRISM.name, CounterKind::Charge, 2);
    assert!(payable(&mut g, generic(2)));
    assert!(!payable(&mut g, generic(3)));
    let spell = g.give(g.me, TWO.name, Zone::Hand);
    g.pick(cast(spell));
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert_eq!(g.s.counters_of(prism, CounterKind::Charge), 0);
    assert!(!g.s.object(prism).is_tapped());
}

#[test]
fn a_counter_removed_by_another_effect_lowers_what_the_source_makes() {
    let mut g = game(Payment::KeepMostPayable);
    let prism = with_counters(&mut g, PRISM.name, CounterKind::Charge, 2);
    assert!(payable(&mut g, generic(2)));
    g.s.board()
        .set_counters(prism, CounterKind::Charge, 1)
        .unwrap();
    assert!(!payable(&mut g, generic(2)));
    assert!(payable(&mut g, generic(1)));
}

/// An ordinary mana ability may be activated at priority, as well as during a payment (see
/// CR 605.3a).
#[test]
fn the_ability_is_offered_at_priority_and_removes_a_counter() {
    let mut g = game(Payment::Manual);
    let prism = with_counters(&mut g, PRISM.name, CounterKind::Charge, 1);
    // A land to play keeps the player's priority.
    g.give(g.me, LAND.name, Zone::Hand);
    let activate = Opt::Activate {
        slot: prism,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    };
    let d = g.current();
    assert!(index_of(&d, activate).is_some());
    g.pick(activate);
    assert_eq!(g.current().prompt.purpose, Purpose::ManaColor);
    g.pick(Opt::Number(ManaColor::Green.index() as u8));
    assert_eq!(g.s.counters_of(prism, CounterKind::Charge), 0);
    assert_eq!(g.s.player(g.me).mana()[ManaColor::Green], 1);
    // With no counter left, it is offered no more.
    let d = g.current();
    assert!(index_of(&d, activate).is_none());
}

/// "Whenever an opponent casts a spell or activates an ability, if mana from a Treasure was spent to
/// cast it or activate it, you gain 10 life."
static WATCHER: CardDef = vellum_card::definition::card(
    "Test Watcher",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::triggered(&Trigger::pays_with_mana_from(
            Players::EachOpponent,
            Subtype::Treasure,
        ))
        .effect(&gain_life(you(), 10))],
        ..Face::EMPTY
    }],
);

/// "{T}, Sacrifice this artifact: Add one mana of any color."
static TREASURE: CardDef = vellum_card::definition::card(
    "Test Treasure",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .subtypes(Subtypes::of(&[Subtype::Treasure]))
        .abilities(&[Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]),
            ManaSet::any_color(1),
        )])],
);

/// "{2}: You gain 1 life."
static SINK: CardDef = vellum_card::definition::card(
    "Test Sink",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::mana(vellum_card::mana("{2}"))).effect(&gain_life(you(), 1))
        ],
        ..Face::EMPTY
    }],
);

/// "{1}, {T}: Add {R}{R}."
static SIGNET: CardDef = vellum_card::definition::card(
    "Test Signet",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana(
            Cost::of(vellum_card::mana("{1}"), &[CostPart::TAP]),
            ManaSet::of(ManaColor::Red, 2),
        )],
        ..Face::EMPTY
    }],
);

static TWO_RED: CardDef = vellum_card::definition::card(
    "Test Two Red",
    &[Face {
        types: Types::SORCERY,
        cost: vellum_card::mana("{R}{R}"),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A game in which the other player has the Watcher and the active one has `permanents`.
fn watched(payment: Payment, permanents: &[&str]) -> (Game, Vec<Slot>) {
    static CARDS: CardTable =
        CardTable::new(&[&LAND, &TREASURE, &WATCHER, &SINK, &SIGNET, &TWO, &TWO_RED]);
    let deck = &[
        (30, LAND.name),
        (6, TREASURE.name),
        (2, WATCHER.name),
        (2, SINK.name),
        (2, SIGNET.name),
        (4, TWO.name),
        (2, TWO_RED.name),
    ];
    let profile = Profile {
        payment,
        ..Profile::EXACT
    };
    let mut g = Game::with(&CARDS, deck, profile);
    g.give(g.them, WATCHER.name, Zone::Battlefield);
    let given = permanents
        .iter()
        .map(|name| g.give(g.me, name, Zone::Battlefield));
    let slots = given.collect();
    (g, slots)
}

/// How often the Watcher triggered, once nothing is left on the stack.
fn times_watched(g: &mut Game) -> i64 {
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
    (i64::from(g.s.player(g.them).life()) - 20) / 10
}

/// CR 601.2i: the spell becomes cast once, however many Treasures paid for it. One paid for with
/// other mana, cast after it in the same turn, doesn't trigger the ability.
#[test]
fn a_spell_paid_for_with_two_treasures_is_noticed_once() {
    let (two, mixed) = ([TREASURE.name; 2], [TREASURE.name, LAND.name]);
    for permanents in [two, mixed] {
        let (mut g, _) = watched(Payment::KeepMostPayable, &permanents);
        let spell = g.give(g.me, TWO.name, Zone::Hand);
        g.pick(cast(spell));
        // Above the spell, which would resolve after it.
        assert_eq!(g.s.stack().len(), 2, "{permanents:?}");
        assert_eq!(times_watched(&mut g), 1, "{permanents:?}");
        for _ in 0..2 {
            g.give(g.me, LAND.name, Zone::Battlefield);
        }
        let spell = g.give(g.me, TWO.name, Zone::Hand);
        g.pick(cast(spell));
        assert_eq!(times_watched(&mut g), 1, "{permanents:?}");
    }
}

/// CR 602.2b: an ability that uses the stack is paid for as a spell is. The Watcher's controller is
/// no opponent of theirs, so their own Treasures are not noticed.
#[test]
fn an_ability_paid_for_with_a_treasure_is_noticed_only_of_an_opponent() {
    let permanents = [SINK.name, TREASURE.name, TREASURE.name];
    let (mut g, slots) = watched(Payment::KeepMostPayable, &permanents);
    let activate = |slot| Opt::Activate {
        slot,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    };
    g.pick(activate(slots[0]));
    assert_eq!(times_watched(&mut g), 1);
    let theirs = permanents.map(|name| g.give(g.them, name, Zone::Battlefield));
    g.main(g.them);
    g.pick(activate(theirs[0]));
    let mine = i64::from(g.s.player(g.me).life());
    assert_eq!(times_watched(&mut g), 1);
    assert_eq!(mine, 21);
}

/// CR 605.3a: a mana ability is activated too, and its own price is paid as any cost is, at
/// priority or while a spell is being paid for.
#[test]
fn a_mana_ability_paid_for_with_a_treasure_is_noticed() {
    let permanents = [SIGNET.name, TREASURE.name];
    let (mut g, slots) = watched(Payment::KeepMostPayable, &permanents);
    let spell = g.give(g.me, TWO_RED.name, Zone::Hand);
    // The Treasure pays {1}, and the {R}{R} that the Signet makes pays for the spell.
    g.pick(cast(spell));
    assert!(g.s.object(slots[0]).is_tapped());
    assert_eq!(g.s.object(slots[1]).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert_eq!(times_watched(&mut g), 1);

    let (mut g, slots) = watched(Payment::Manual, &permanents);
    g.give(g.me, TWO_RED.name, Zone::Hand);
    g.pick(Opt::Activate {
        slot: slots[0],
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    });
    while g.current().kind == DecisionKind::ManaPayment {
        g.choose(Choice(0));
    }
    assert_eq!(g.s.object(slots[1]).zone(), Zone::Graveyard);
    assert_eq!(g.s.player(g.me).mana()[ManaColor::Red], 2);
    // What it triggered resolves before the player may cast the spell.
    g.decide();
    assert_eq!(times_watched(&mut g), 1);
}

/// "{T}, Remove any number of charge counters from this artifact: Add {B}, then add an
/// additional {B} for each charge counter removed this way."
static BATTERY: CardDef = vellum_card::definition::card(
    "Test Battery",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana_of(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::remove_any_number(CounterKind::Charge),
            ]),
            &[
                Term::one(ManaColor::Black),
                Term::counted(ManaColor::Black, Amount::Paid(PaidAmount::CountersPaid)),
            ],
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A Swamp with "{2}, {T}: Add {B} for each Swamp you control."
static COFFERS: CardDef = vellum_card::definition::card(
    "Test Coffers",
    &[Face {
        types: Types::LAND,
        subtypes: crate::facade::card::SubtypeWords::new(Subtypes::of(&[Subtype::Swamp])),
        abilities: &[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
            Ability::mana_of(
                Cost::of(ManaCost::generic(2), &[CostPart::TAP]),
                &[Term::counted(
                    ManaColor::Black,
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Swamp),
                        yours(),
                    ]))),
                )],
            ),
        ],
        ..Face::EMPTY
    }],
);

static FOUR: CardDef = vellum_card::definition::card(
    "Test Four",
    &[Face {
        types: Types::SORCERY,
        cost: vellum_card::mana("{4}"),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

#[test]
fn a_battery_pays_the_price_of_coffers_among_tapped_swamps() {
    static CARDS: CardTable = CardTable::new(&[&LAND, &BATTERY, &COFFERS, &FOUR]);
    let deck = &[
        (30, LAND.name),
        (4, BATTERY.name),
        (6, COFFERS.name),
        (2, FOUR.name),
    ];
    for counters in [1, 2] {
        let mut g = Game::with(&CARDS, deck, Profile::EXACT);
        let battery = with_counters(&mut g, BATTERY.name, CounterKind::Charge, counters);
        for _ in 0..4 {
            let swamp = g.give(g.me, COFFERS.name, Zone::Battlefield);
            g.s.board().set_tapped(swamp, true);
        }
        g.give(g.me, COFFERS.name, Zone::Battlefield);
        assert!(payable(&mut g, generic(4)), "{counters} counters");
        // With two counters, the Battery and Coffers' own {B} pay too, so the player chooses.
        if counters == 1 {
            let spell = g.give(g.me, FOUR.name, Zone::Hand);
            g.pick(cast(spell));
            assert_eq!(g.s.object(spell).zone(), Zone::Stack);
            assert!(g.s.object(battery).is_tapped());
            assert_eq!(g.s.counters_of(battery, CounterKind::Charge), 0);
        }
    }
}
