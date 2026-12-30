//! The colors of mana spent to cast a spell, which converge reads (`PaidAmount::ColorsSpent`):
//! recorded by every way of paying, offered as separate payment plans, and zero for a copy.

use vellum_card::{
    Ability, Amount, CardDef, Effect, Face, ManaColor, ManaSet, Objects, PaidAmount, Players,
    SpecIx, TargetSpec, Types, definition::Shape,
};

use super::cast::{Game, ISLAND, cast};
use super::{DUAL, LAND};
use crate::facade::card::FaceIx;
use crate::facade::ids::Slot;
use crate::facade::mana::{self, Paying};
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::{Bitboard, CardTable, DecisionKind, Opt, Payment, Profile};

/// "You gain life equal to the number of colors of mana spent to cast this spell."
static CONVERGE: CardDef = CardDef {
    name: "Test Converging Gift",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::INSTANT,
        cost: vellum_card::mana("{1}{W}"),
        abilities: &[Ability::spell().effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Paid(PaidAmount::ColorsSpent),
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// The same cost and a fixed amount: "You gain 1 life."
static PLAIN: CardDef = CardDef {
    name: "Test Plain Gift",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::INSTANT,
        cost: vellum_card::mana("{1}{W}"),
        abilities: &[Ability::spell().effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Fixed(1),
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// {X}{W}: "You gain life equal to the number of colors of mana spent to cast this spell."
static CONVERGE_X: CardDef = CardDef {
    name: "Test Converging X",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::INSTANT,
        cost: vellum_card::mana("{X}{W}"),
        abilities: CONVERGE.faces[0].abilities,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Copy target spell." For free.
static COPY: CardDef = CardDef {
    name: "Test Free Copy",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&Effect::CopySpell {
                spells: Objects::Target(SpecIx::new(0)),
                count: Amount::Fixed(1),
                except: None,
                new_targets: false,
                controller: Players::You,
            })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "{T}: Add {C}."
static WASTES: CardDef = CardDef {
    name: "Test Colorless Land",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::LAND,
        abilities: &[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// {6}{W}: "You gain life equal to the number of colors of mana spent to cast this spell."
static CONVERGE_SEVEN: CardDef = CardDef {
    name: "Test Converging Seven",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::INSTANT,
        cost: vellum_card::mana("{6}{W}"),
        abilities: CONVERGE.faces[0].abilities,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "{T}: Add {W} or {B}."
static WB_LAND: CardDef = CardDef {
    name: "Test WB Land",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::LAND,
        abilities: &[
            Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        ],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "{T}: Add {W}, {U}, {R}, or {G}."
static WURG_LAND: CardDef = CardDef {
    name: "Test WURG Land",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::LAND,
        abilities: &[
            Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        ],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "{T}: Add one mana of any color."
static ANY_COLOR_LAND: CardDef = CardDef {
    name: "Test Any Color Land",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::LAND,
        abilities: &[Ability::tap_for_mana(ManaSet::any_color(1))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[
    &CONVERGE,
    &CONVERGE_X,
    &CONVERGE_SEVEN,
    &PLAIN,
    &COPY,
    &LAND,
    &ISLAND,
    &DUAL,
    &WASTES,
    &WB_LAND,
    &WURG_LAND,
    &ANY_COLOR_LAND,
]);
static WITHOUT: CardTable = CardTable::new(&[&PLAIN, &COPY, &LAND, &ISLAND, &DUAL, &WASTES]);

const DECK: &[(u8, &str)] = &[
    (4, "Test Converging Gift"),
    (2, "Test Converging X"),
    (4, "Test Plain Gift"),
    (4, "Test Free Copy"),
    (8, "Test Land"),
    (8, "Test Island"),
    (5, "Test Dual"),
    (5, "Test Colorless Land"),
];
const DECK_WITHOUT: &[(u8, &str)] = &[
    (8, "Test Plain Gift"),
    (4, "Test Free Copy"),
    (8, "Test Land"),
    (8, "Test Island"),
    (6, "Test Dual"),
    (6, "Test Colorless Land"),
];

const DECK_MANY: &[(u8, &str)] = &[
    (10, "Test Converging Seven"),
    (10, "Test WB Land"),
    (14, "Test WURG Land"),
    (14, "Test Any Color Land"),
];

fn game(payment: Payment) -> Game {
    Game::with(
        &CARDS,
        DECK,
        Profile {
            payment,
            ..Profile::EXACT
        },
    )
}

fn life(g: &Game) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(g.me).life())
}

/// Gives the starting player `lands` on the battlefield and `spell` in hand.
fn board(g: &mut Game, lands: &[&CardDef], spell: &CardDef) -> Slot {
    for land in lands {
        g.give(g.me, land.name, Zone::Battlefield);
    }
    g.give(g.me, spell.name, Zone::Hand)
}

/// The life the converge spell gains, cast with Auto Pay from `lands`: the one plan they offer,
/// or the first of several.
fn gained_with(lands: &[&CardDef]) -> i64 {
    let mut g = game(Payment::KeepMostPayable);
    let spell = board(&mut g, lands, &CONVERGE);
    let before = life(&g);
    g.pick(cast(spell));
    if g.current().kind == DecisionKind::PaymentPlan {
        g.pick(Opt::Plan(0));
    }
    g.pass_both();
    life(&g) - before
}

#[test]
fn a_spell_paid_with_white_and_blue_reads_two_and_with_two_white_one() {
    assert_eq!(gained_with(&[&LAND, &ISLAND]), 2);
    assert_eq!(gained_with(&[&LAND, &LAND]), 1);
}

#[test]
fn colorless_mana_adds_no_color() {
    assert_eq!(gained_with(&[&LAND, &WASTES]), 1);
}

#[test]
fn a_copy_of_the_spell_was_not_cast_and_reads_zero() {
    let mut g = game(Payment::KeepMostPayable);
    let spell = board(&mut g, &[&LAND, &ISLAND], &CONVERGE);
    let copy = g.give(g.me, COPY.name, Zone::Hand);
    let before = life(&g);
    g.pick(cast(spell));
    // The converge spell is the copy's one legal target, which the game takes.
    g.pick(cast(copy));
    // The copy spell resolves, then the copy it made, then the spell.
    g.pass_both();
    g.pass_both();
    assert_eq!(life(&g), before, "the copy gains nothing");
    g.pass_both();
    assert_eq!(life(&g), before + 2);
}

#[test]
fn a_manual_payment_records_the_colors_of_each_mana_spent() {
    let mut g = game(Payment::Manual);
    let spell = board(&mut g, &[&LAND, &ISLAND], &CONVERGE);
    let island =
        g.s.battlefield()
            .iter()
            .copied()
            .find(|&slot| g.s.definition_name(&g.t, slot) == ISLAND.name);
    let before = life(&g);
    g.pick(cast(spell));
    assert_eq!(g.current().kind, DecisionKind::ManaPayment);
    g.pick(Opt::Mana {
        slot: island.unwrap(),
        color: ManaColor::Blue,
    });
    if g.current().kind == DecisionKind::ManaPayment {
        g.pick(Opt::Pool(ManaColor::White));
    }
    g.pass_both();
    assert_eq!(life(&g), before + 2);
}

/// A dual land and a Plains pay {1}{W} with white alone or with white and blue: one plan for
/// each, the more colors first.
#[test]
fn the_plans_for_a_spell_that_reads_colors_differ_by_the_colors_spent() {
    for (choice, gained) in [(0, 2), (1, 1)] {
        let mut g = game(Payment::KeepMostPayable);
        let spell = board(&mut g, &[&LAND, &DUAL], &CONVERGE);
        let before = life(&g);
        g.pick(cast(spell));
        let d = g.current();
        assert_eq!(d.kind, DecisionKind::PaymentPlan);
        assert_eq!(d.len(), 2);
        g.pick(Opt::Plan(choice));
        g.pass_both();
        assert_eq!(life(&g) - before, gained);
    }
}

/// The plans for a spell that doesn't read the colors spent, on one board in a game with a
/// converge card and in one without: the same list.
#[test]
fn the_plans_for_any_other_spell_are_as_in_a_game_without_converge() {
    let plans = |cards: &'static CardTable, deck: &'static [(u8, &'static str)]| {
        let mut g = Game::with(cards, deck, Profile::EXACT);
        let spell = board(&mut g, &[&LAND, &DUAL, &ISLAND, &WASTES, &DUAL], &PLAIN);
        // Settles the board's derived state, as a priority decision does.
        g.current();
        let paying = Paying::casting(&g.s, &g.t, spell, FaceIx::FRONT);
        let cost = PLAIN.faces[0].cost;
        let mut sink = Sink::off();
        let found = mana::plans(
            &g.s,
            &g.t,
            &mut sink,
            g.me,
            cost,
            Bitboard::EMPTY,
            false,
            paying,
        )
        .unwrap();
        found.iter().map(|p| (*p).clone()).collect::<Vec<_>>()
    };
    let with = plans(&CARDS, DECK);
    assert!(!with.is_empty());
    assert_eq!(with, plans(&WITHOUT, DECK_WITHOUT));
}

/// X is chosen before the mana is paid, so a rollout sets the X of {X}{W} to the colors the
/// player's sources could add beyond white: blue from an Island and a dual land, and nothing
/// from a colorless land.
#[test]
fn the_x_worth_choosing_counts_the_colors_beyond_those_the_cost_requires() {
    let mut g = game(Payment::KeepMostPayable);
    let spell = board(&mut g, &[&LAND, &ISLAND, &DUAL, &WASTES], &CONVERGE_X);
    assert_eq!(
        crate::facade::converge_x(&g.s, &g.t, g.me),
        None,
        "nothing is being cast"
    );
    g.pick(cast(spell));
    assert_eq!(g.current().kind, DecisionKind::X);
    assert_eq!(crate::facade::converge_x(&g.s, &g.t, g.me), Some(1));
}

/// One source that makes W or B followed by six sources that each make W, U, R or G has 4^6
/// leaves under unit-by-unit search with unit 0 as W, so a fixed leaf cutoff misses B and
/// WUBRG. The grouped memoized search offers the five-color plan and spends all five colors.
#[test]
fn five_color_plan_is_offered_with_many_multicolor_sources() {
    let mut g = Game::with(
        &CARDS,
        DECK_MANY,
        Profile {
            payment: Payment::KeepMostPayable,
            ..Profile::EXACT
        },
    );
    let spell = board(
        &mut g,
        &[
            &WB_LAND, &WURG_LAND, &WURG_LAND, &WURG_LAND, &WURG_LAND, &WURG_LAND, &WURG_LAND,
        ],
        &CONVERGE_SEVEN,
    );
    let before = life(&g);
    g.pick(cast(spell));
    assert_eq!(g.current().kind, DecisionKind::PaymentPlan);
    // Plans are ordered with more colors first, so plan 0 spends all five colors.
    g.pick(Opt::Plan(0));
    g.pass_both();
    assert_eq!(life(&g) - before, 5);
}

/// Seven sources that each make any color reach every non-empty color mask compatible with the
/// cost, and grouping identical units keeps the search bounded by multiset splits (C(11, 4) =
/// 330 leaves and 1 memo entry) instead of 5^7 = 78,125 unit-by-unit leaves.
#[test]
fn seven_any_color_sources_list_every_reachable_mask_in_few_steps() {
    let mut g = Game::with(
        &CARDS,
        DECK_MANY,
        Profile {
            payment: Payment::KeepMostPayable,
            ..Profile::EXACT
        },
    );
    let spell = board(
        &mut g,
        &[
            &ANY_COLOR_LAND,
            &ANY_COLOR_LAND,
            &ANY_COLOR_LAND,
            &ANY_COLOR_LAND,
            &ANY_COLOR_LAND,
            &ANY_COLOR_LAND,
            &ANY_COLOR_LAND,
        ],
        &CONVERGE_SEVEN,
    );
    let before = life(&g);
    g.pick(cast(spell));
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::PaymentPlan);
    assert_eq!(d.len(), 16, "all 16 masks containing white must be offered");
    g.pick(Opt::Plan(0));
    g.pass_both();
    assert_eq!(life(&g) - before, 5);
}

/// "Whenever you cast an instant spell, you gain life equal to the number of colors of mana spent
/// to cast that spell."
static CAST_WATCHER: CardDef = CardDef {
    name: "Test Cast Colors Watcher",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::triggered(&vellum_card::Trigger::casts(
            Players::You,
            vellum_card::Filter::Types(Types::INSTANT),
        ))
        .effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Paid(PaidAmount::ColorsSpentOf(Objects::TriggeredOn)),
        })],
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// {W}{U} instant that does nothing.
static TWO_COLOR_INSTANT: CardDef = CardDef {
    name: "Test Two Color Instant",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::INSTANT,
        cost: vellum_card::mana("{W}{U}"),
        abilities: &[Ability::spell().effect(&Effect::Sequence(&[]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// {U} instant that does nothing.
static ONE_COLOR_INSTANT: CardDef = CardDef {
    name: "Test One Color Instant",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::INSTANT,
        cost: vellum_card::mana("{U}"),
        abilities: &[Ability::spell().effect(&Effect::Sequence(&[]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// Free counterspell.
static FREE_COUNTER: CardDef = CardDef {
    name: "Test Free Counter",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&Effect::Counter(Objects::Target(SpecIx::new(0))))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// {3} creature: "When this creature enters, exile target permanent an opponent controls with
/// mana value less than or equal to the number of colors of mana spent to cast this creature."
static CONVERGE_EXILER: CardDef = CardDef {
    name: "Test Converge Exiler",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        cost: vellum_card::mana("{3}"),
        power: Some(3),
        toughness: Some(3),
        abilities: &[Ability::triggered(&vellum_card::Trigger::ENTERS)
            .target(&TargetSpec::one(
                vellum_card::TargetKind::Permanent,
                vellum_card::Filter::All(&[
                    vellum_card::Filter::Whose(&Players::EachOpponent),
                    vellum_card::Filter::Stat {
                        stat: vellum_card::Stat::ManaValue,
                        cmp: vellum_card::Comparison::AtMost,
                        value: vellum_card::StatValue::Amount(&Amount::Paid(
                            PaidAmount::ColorsSpent,
                        )),
                    },
                ]),
            ))
            .effect(&Effect::Exile(Objects::Target(SpecIx::new(0))))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static MV2_CREATURE: CardDef = CardDef {
    name: "Test MV2 Creature",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        cost: vellum_card::mana("{2}"),
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static MV3_CREATURE: CardDef = CardDef {
    name: "Test MV3 Creature",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        cost: vellum_card::mana("{3}"),
        power: Some(3),
        toughness: Some(3),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static FREE_DESTROY: CardDef = CardDef {
    name: "Test Free Destroy",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&Effect::Destroy {
                objects: Objects::Target(SpecIx::new(0)),
                regeneration: vellum_card::Regeneration::Allowed,
            })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static DEPARTED_CARDS: CardTable = CardTable::new(&[
    &CAST_WATCHER,
    &TWO_COLOR_INSTANT,
    &ONE_COLOR_INSTANT,
    &FREE_COUNTER,
    &CONVERGE_EXILER,
    &MV2_CREATURE,
    &MV3_CREATURE,
    &FREE_DESTROY,
    &LAND,
    &ISLAND,
    &WASTES,
]);

const DEPARTED_DECK: &[(u8, &str)] = &[
    (4, "Test Cast Colors Watcher"),
    (4, "Test Two Color Instant"),
    (4, "Test One Color Instant"),
    (4, "Test Free Counter"),
    (4, "Test Converge Exiler"),
    (4, "Test MV2 Creature"),
    (4, "Test MV3 Creature"),
    (4, "Test Free Destroy"),
    (4, "Test Land"),
    (4, "Test Island"),
    (4, "Test Colorless Land"),
];

/// A two-color spell countered before its cast trigger resolves still reports 2 colors via
/// last-known information (CR 608.2h), even after a new one-color spell is cast while the first
/// trigger is still on the stack.
#[test]
fn departed_spell_colors_spent_survives_counter_and_new_cast() {
    let mut g = Game::with(&DEPARTED_CARDS, DEPARTED_DECK, Profile::EXACT);
    g.give(g.me, CAST_WATCHER.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Battlefield);
    g.give(g.me, ISLAND.name, Zone::Battlefield);
    g.give(g.me, ISLAND.name, Zone::Battlefield);
    let two_color = g.give(g.me, TWO_COLOR_INSTANT.name, Zone::Hand);
    let one_color = g.give(g.me, ONE_COLOR_INSTANT.name, Zone::Hand);
    let counter = g.give(g.them, FREE_COUNTER.name, Zone::Hand);
    let before = life(&g);

    g.pick(cast(two_color));
    // P0 passes priority; P1 counters the two-color spell before the cast trigger resolves.
    g.pick(Opt::Pass);
    g.pick(cast(counter));
    if g.current().kind == DecisionKind::Target {
        g.pick(Opt::Object(two_color));
    }
    g.pass_both();
    assert_eq!(g.s.object(two_color).zone(), Zone::Graveyard);

    // Before the departed spell's trigger resolves, P0 casts a one-color spell.
    g.pick(cast(one_color));
    // Resolve second trigger (+1), second spell, then first trigger (+2).
    g.pass_both();
    assert_eq!(life(&g) - before, 1);
    g.pass_both();
    g.pass_both();
    assert_eq!(life(&g) - before, 3);
}

/// An enters trigger bounded by `PaidAmount::ColorsSpent` refuses targets with higher mana value and
/// still exiles its chosen target if the source leaves the battlefield before resolution.
#[test]
fn enters_target_bounded_by_colors_spent_rejects_higher_mv_and_survives_departure() {
    let mut g = Game::with(&DEPARTED_CARDS, DEPARTED_DECK, Profile::EXACT);
    g.give(g.me, LAND.name, Zone::Battlefield);
    g.give(g.me, ISLAND.name, Zone::Battlefield);
    g.give(g.me, WASTES.name, Zone::Battlefield);
    let exiler = g.give(g.me, CONVERGE_EXILER.name, Zone::Hand);
    let mv2 = g.give(g.them, MV2_CREATURE.name, Zone::Battlefield);
    let mv3 = g.give(g.them, MV3_CREATURE.name, Zone::Battlefield);
    let destroy = g.give(g.them, FREE_DESTROY.name, Zone::Hand);

    g.pick(cast(exiler));
    // Resolve the creature spell; its enters trigger now chooses a target (2 colors spent).
    g.pass_both();
    // Only MV 2 is legal (MV 3 is excluded), so the sole legal target is chosen automatically or
    // offered without MV 3.
    if g.current().kind == DecisionKind::Target {
        let targets: Vec<Opt> = g.current().candidates.options().collect();
        assert_eq!(targets, vec![Opt::Object(mv2)]);
        g.pick(Opt::Object(mv2));
    }
    // P1 destroys the exiler before its enters trigger resolves.
    g.pick(Opt::Pass);
    g.pick(cast(destroy));
    if g.current().kind == DecisionKind::Target {
        g.pick_object(exiler);
    }
    g.pass_both();
    assert_eq!(g.s.object(exiler).zone(), Zone::Graveyard);

    // Trigger still resolves and exiles MV 2; MV 3 remains untouched.
    g.pass_both();
    assert_eq!(g.s.object(mv2).zone(), Zone::Exile);
    assert_eq!(g.s.object(mv3).zone(), Zone::Battlefield);
}
