//! Costs that act on their own permanent or on the one that granted the ability, and costs that
//! counters of any kinds pay: whose permanent pays, and what the mana for the rest of the cost
//! may take first (see [CR 601.2g]): "Mana abilities must be activated before costs are paid."
//!
//! [CR 601.2g]: https://yawgatog.com/resources/magic-rules/#R6012g

use super::LAND;
use super::cast::{BEAR, Game, cast};
use crate::facade::bitboard::Bitboard;
use crate::facade::ids::Slot;
use crate::facade::mana::{self, Paying};
use crate::facade::replacement::event::Sink;
use crate::facade::state::CounterKind;
use crate::facade::{CardTable, Decision, Decklist, Opt, Profile, reference};
use vellum_card::effect::build::{
    gain_life, granter, modify, return_to_hand, sequence, target, you,
};
use vellum_card::prelude::CANT_BE_SACRIFICED;
use vellum_card::{
    Ability, Amount, CardDef, CastingOption, Castings, Chosen, Cost, CostAction, CostPart, Dealing,
    Duration, Effect, Face, FaceIx, Filter, LayerSpec, ManaColor, ManaCost, ManaSet, Measure,
    Modification, ObjectAbility, Objects, Players, Purpose, Subject, TargetSpec, Term, Trigger,
    Types, Zone,
};

const PLUS: CounterKind = CounterKind::PlusOne;
const CHARGE: CounterKind = CounterKind::Charge;

/// "{1}, {T}, Tap [this Equipment]: You gain 1 life."
static TAP_POLE: [Ability; 1] = [Ability::activated(Cost::of(
    vellum_card::mana("{1}"),
    &[CostPart::TAP, CostPart::tap_granter()],
))
.effect(&gain_life(you(), 1))];

/// An Equipment that gives [`TAP_POLE`], and taps for {C} itself.
static POLE: CardDef = vellum_card::definition::card(
    "Test Pole",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::grant(0)],
            }),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        ],
        grants: &TAP_POLE,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "{1}, Sacrifice [this Equipment]: You gain 1 life."
static SPEND: [Ability; 1] = [Ability::activated(Cost::of(
    vellum_card::mana("{1}"),
    &[CostPart::sacrifice_granter()],
))
.effect(&gain_life(you(), 1))];

const GIVES: Ability = Ability::static_ability(&LayerSpec {
    affected: Objects::AttachedTo,
    condition: None,
    modifications: &[Modification::grant(0)],
});

/// An Equipment that gives [`SPEND`].
static MALLET: CardDef = vellum_card::definition::card(
    "Test Mallet",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[GIVES],
        grants: &SPEND,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// An Equipment that gives [`SPEND`] and can't be sacrificed.
static ANVIL: CardDef = vellum_card::definition::card(
    "Test Anvil",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[GIVES, Ability::rule_change(&CANT_BE_SACRIFICED)],
        grants: &SPEND,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "{1}, Unattach [this Equipment]: You gain 1 life. Return [this Equipment] to its owner's hand."
static UNSTRAP: [Ability; 1] = [Ability::activated(Cost::of(
    vellum_card::mana("{1}"),
    &[CostPart::unattach_granter()],
))
.effect(&sequence(&[gain_life(you(), 1), return_to_hand(granter())]))];

/// An Equipment that gives [`UNSTRAP`] and +2/+0.
static STRAP: CardDef = vellum_card::definition::card(
    "Test Strap",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            GIVES,
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::ModifyPt(2, 0)],
            }),
        ],
        grants: &UNSTRAP,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Target creature gains [`TAP_POLE`] until end of turn."
static LESSON: CardDef = vellum_card::definition::card(
    "Test Lesson",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::grant(0)],
                Duration::EndOfTurn,
            ))],
        grants: &TAP_POLE,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Remove five +1/+1 counters from this creature: Add {W}{W}{U}{U}{B}{B}{R}{R}{G}{G}. Activate
/// only once each turn."
static ENGINE: CardDef = vellum_card::definition::card(
    "Test Engine",
    &[Face {
        types: Types::CREATURE,
        power: Some(4),
        toughness: Some(4),
        abilities: &[Ability::mana_of(
            Cost::of_parts(&[CostPart::remove_n(CounterKind::PlusOne, 5)]),
            &[
                Term::of(ManaColor::White, 2),
                Term::of(ManaColor::Blue, 2),
                Term::of(ManaColor::Black, 2),
                Term::of(ManaColor::Red, 2),
                Term::of(ManaColor::Green, 2),
            ],
        )
        .once_each_turn()],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Remove two +1/+1 counters from this artifact: Add {W}{U}. Activate only once each turn.", "{2},
/// Remove two +1/+1 counters from among artifacts you control: You gain 1 life."
static MOTOR: CardDef = vellum_card::definition::card(
    "Test Motor",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::mana_of(
                Cost::of_parts(&[CostPart::remove_n(CounterKind::PlusOne, 2)]),
                &[Term::one(ManaColor::White), Term::one(ManaColor::Blue)],
            )
            .once_each_turn(),
            Ability::activated(Cost::of(
                vellum_card::mana("{2}"),
                &[CostPart::remove_counters_among(
                    CounterKind::PlusOne,
                    2,
                    Filter::Types(Types::ARTIFACT),
                )],
            ))
            .effect(&gain_life(you(), 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "You may cast this card from your graveyard by removing three counters from among creatures
/// you control in addition to paying its other costs."
static WURM: CardDef = vellum_card::definition::card(
    "Test Wurm",
    &[Face {
        types: Types::CREATURE,
        cost: vellum_card::mana("{2}"),
        has_mana_cost: true,
        power: Some(7),
        toughness: Some(7),
        casting: &[CastingOption::FromGraveyard {
            only_if: None,
            parts: &[CostPart::remove_any_counters_among(
                3,
                Filter::Types(Types::CREATURE),
            )],
            enters_with: None,
        }],
        ..Face::EMPTY
    }],
);

/// "Whenever a creature you control deals combat damage, put that many +1/+1 counters on it."
static GROWTH: CardDef = vellum_card::definition::card(
    "Test Growth",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::triggered(
            &const {
                Trigger::deals_in_all(
                    Subject::A(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    Dealing::Combat,
                )
            },
        )
        .effect(&Effect::AddCounters {
            objects: Objects::TriggeredOn,
            kind: CounterKind::PlusOne,
            count: Amount::Carried,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Tap an untapped artifact you control: Add {U}."
static TUTOR: CardDef = vellum_card::definition::card(
    "Test Tutor",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::ARTIFACT),
                    measure: Measure::Count(1),
                    other: false,
                },
            )]),
            ManaSet::one(ManaColor::Blue),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Sacrifice an artifact: Add {C}{C}."
static FURNACE: CardDef = vellum_card::definition::card(
    "Test Furnace",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))]),
            ManaSet::of(ManaColor::Colorless, 2),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Sacrifice a creature: Add {C}{C}."
static ALTAR: CardDef = vellum_card::definition::card(
    "Test Altar",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::CREATURE))]),
            ManaSet::of(ManaColor::Colorless, 2),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "{1}, Sacrifice this artifact: You gain 1 life."
static RELIC: CardDef = vellum_card::definition::card(
    "Test Relic",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::of(
            vellum_card::mana("{1}"),
            &[CostPart::This(CostAction::Sacrifice)],
        ))
        .effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

fn game() -> Game {
    static CARDS: CardTable = CardTable::new(&[
        &LAND, &BEAR, &POLE, &LESSON, &ENGINE, &MOTOR, &WURM, &GROWTH, &MALLET, &ANVIL, &TUTOR,
        &FURNACE, &RELIC, &STRAP, &ALTAR,
    ]);
    const DECK: &Decklist = &[
        (20, LAND.name),
        (4, BEAR.name),
        (4, POLE.name),
        (2, LESSON.name),
        (2, ENGINE.name),
        (2, MOTOR.name),
        (4, WURM.name),
        (2, GROWTH.name),
        (2, MALLET.name),
        (2, ANVIL.name),
        (2, TUTOR.name),
        (2, FURNACE.name),
        (2, RELIC.name),
        (2, STRAP.name),
        (2, ALTAR.name),
    ];
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn put(g: &mut Game, slot: Slot, kind: CounterKind, n: u8) {
    g.s.board().set_counters(slot, kind, n).unwrap();
}

/// The activations of the abilities `slot` is granted that the open decision offers.
fn granted(d: &Decision, slot: Slot) -> Vec<Opt> {
    (0..d.len())
        .filter_map(|i| d.candidates.option(crate::facade::Choice(i as u16)))
        .filter(|opt| {
            matches!(opt, Opt::Activate { slot: on, ability: ObjectAbility::Granted(_) }
                if *on == slot)
        })
        .collect()
}

/// Passes priority until the stack is empty.
fn resolve(g: &mut Game) {
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
}

#[test]
fn each_of_two_equipment_pays_for_the_ability_it_grants() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let poles = [0, 1].map(|_| g.give(g.me, POLE.name, Zone::Battlefield));
    g.give(g.me, LAND.name, Zone::Battlefield);
    for pole in poles {
        g.s.board().attach(pole, bear);
    }
    let d = g.current();
    let offered = granted(&d, bear);
    assert_eq!(offered.len(), 2, "one for each Equipment: {d:?}");
    g.pick(offered[1]);
    assert!(g.s.object(bear).is_tapped());
    assert_eq!(
        poles.map(|pole| g.s.object(pole).is_tapped()),
        [false, true]
    );
}

#[test]
fn a_creature_taps_an_equipment_that_another_player_controls() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let pole = g.give(g.them, POLE.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Battlefield);
    g.s.board().attach(pole, bear);
    let offered = granted(&g.current(), bear);
    assert_eq!(offered.len(), 1);
    g.pick(offered[0]);
    assert!(g.s.object(pole).is_tapped());
    let life = g.s.player(g.me).life();
    resolve(&mut g);
    assert_eq!(g.s.player(g.me).life(), life + 1);
}

#[test]
fn an_equipment_tapped_for_the_cost_makes_no_mana_for_it() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let pole = g.give(g.me, POLE.name, Zone::Battlefield);
    g.s.board().attach(pole, bear);
    assert!(
        granted(&g.current(), bear).is_empty(),
        "the only mana is the Equipment's"
    );
    let land = g.give(g.me, LAND.name, Zone::Battlefield);
    let offered = granted(&g.current(), bear);
    assert_eq!(offered.len(), 1);
    g.pick(offered[0]);
    assert!(g.s.object(land).is_tapped());
    assert!(g.s.object(pole).is_tapped());
}

#[test]
fn an_ability_that_no_permanent_grants_has_nothing_to_tap() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Battlefield);
    let lesson = g.give(g.me, LESSON.name, Zone::Hand);
    g.pick(cast(lesson));
    resolve(&mut g);
    assert!(granted(&g.current(), bear).is_empty());
}

#[test]
fn each_of_two_equipment_is_sacrificed_for_the_ability_it_grants() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let mallets = [0, 1].map(|_| g.give(g.me, MALLET.name, Zone::Battlefield));
    g.give(g.me, LAND.name, Zone::Battlefield);
    for mallet in mallets {
        g.s.board().attach(mallet, bear);
    }
    let offered = granted(&g.current(), bear);
    assert_eq!(offered.len(), 2, "one for each Equipment");
    g.pick(offered[1]);
    assert_eq!(
        mallets.map(|mallet| g.s.object(mallet).zone()),
        [Zone::Battlefield, Zone::Graveyard]
    );
    let life = g.s.player(g.me).life();
    resolve(&mut g);
    assert_eq!(g.s.player(g.me).life(), life + 1);
}

/// See CR 701.21a: "A player can’t sacrifice something that isn’t a permanent, or something
/// that’s a permanent they don’t control."
#[test]
fn a_creature_cannot_sacrifice_an_equipment_that_another_player_controls() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let mallet = g.give(g.them, MALLET.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Battlefield);
    g.s.board().attach(mallet, bear);
    assert!(granted(&g.current(), bear).is_empty());
}

#[test]
fn an_equipment_that_cannot_be_sacrificed_pays_for_nothing() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let anvil = g.give(g.me, ANVIL.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Battlefield);
    g.s.board().attach(anvil, bear);
    assert!(granted(&g.current(), bear).is_empty());
}

/// The permanent that a cost sacrifices, and the activation of it to offer: a [`MALLET`] on a
/// creature, which grants it, or a [`RELIC`], which has it.
fn sacrificed_by_its_cost(g: &mut Game, is_granted: bool) -> (Slot, Vec<Opt>) {
    if is_granted {
        let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
        let mallet = g.give(g.me, MALLET.name, Zone::Battlefield);
        g.s.board().attach(mallet, bear);
        (mallet, granted(&g.current(), bear))
    } else {
        let relic = g.give(g.me, RELIC.name, Zone::Battlefield);
        let d = g.current();
        let offered = (0..d.len())
            .filter_map(|i| d.candidates.option(crate::facade::Choice(i as u16)))
            .filter(|opt| matches!(opt, Opt::Activate { slot, .. } if *slot == relic))
            .collect();
        (relic, offered)
    }
}

/// See CR 601.2g: "Mana abilities must be activated before costs are paid." A tapped permanent
/// can still be sacrificed, so it pays for the mana first.
#[test]
fn a_permanent_that_a_cost_sacrifices_is_tapped_for_its_mana_first() {
    for is_granted in [true, false] {
        for outlets in [&[TUTOR.name][..], &[FURNACE.name, TUTOR.name]] {
            let mut g = game();
            for name in outlets {
                g.give(g.me, name, Zone::Battlefield);
            }
            let (spent, offered) = sacrificed_by_its_cost(&mut g, is_granted);
            assert_eq!(offered.len(), 1, "granted: {is_granted}, {outlets:?}");
            let life = g.s.player(g.me).life();
            g.pick(offered[0]);
            resolve(&mut g);
            assert_eq!(g.s.object(spent).zone(), Zone::Graveyard);
            assert_eq!(g.s.player(g.me).life(), life + 1);
        }
    }
}

/// See CR 601.2h: "The player pays the total cost." A permanent sacrificed for mana is not
/// there to be sacrificed for the cost.
#[test]
fn a_permanent_that_a_cost_sacrifices_is_not_sacrificed_for_its_mana() {
    for is_granted in [true, false] {
        let mut g = game();
        g.give(g.me, FURNACE.name, Zone::Battlefield);
        let (_, offered) = sacrificed_by_its_cost(&mut g, is_granted);
        assert!(offered.is_empty(), "granted: {is_granted}");
    }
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
fn the_reference_payer_agrees_on_a_pair_of_counters() {
    for (counters, makes) in [(1, 0), (2, 2), (3, 2), (5, 2)] {
        let mut g = game();
        let motor = g.give(g.me, MOTOR.name, Zone::Battlefield);
        put(&mut g, motor, PLUS, counters);
        g.give(g.me, LAND.name, Zone::Battlefield);
        for n in 1..=4 {
            let cost = ManaCost::new(n, [0; 6]);
            assert_eq!(payable(&mut g, cost), n <= makes + 1, "{counters} for {n}");
        }
    }
}

#[test]
fn mana_that_spends_the_counters_leaves_none_for_an_ability() {
    for (counters, able) in [(3, false), (4, true)] {
        let mut g = game();
        let motor = g.give(g.me, MOTOR.name, Zone::Battlefield);
        put(&mut g, motor, PLUS, counters);
        let gain = Opt::Activate {
            slot: motor,
            ability: ObjectAbility::Own(vellum_card::AbilityIx::new(1)),
        };
        let d = g.current();
        assert_eq!(
            super::cast::index_of(&d, gain).is_some(),
            able,
            "{counters}"
        );
        if able {
            g.pick(gain);
            assert_eq!(g.s.counters_of(motor, PLUS), 0);
            assert_eq!(g.s.stack().len(), 1);
        }
    }
}

#[test]
fn five_counters_make_ten_mana_once() {
    for (counters, tapped, makes) in [
        (4, false, 0),
        (5, false, 10),
        (5, true, 10),
        (10, false, 10),
    ] {
        let mut g = game();
        let engine = g.give(g.me, ENGINE.name, Zone::Battlefield);
        put(&mut g, engine, PLUS, counters);
        if tapped {
            g.s.board().set_tapped(engine, true);
        }
        let generic = |n| ManaCost::new(n, [0; 6]);
        assert_eq!(payable(&mut g, generic(1)), makes > 0, "{counters}");
        assert_eq!(payable(&mut g, generic(10)), makes == 10, "{counters}");
        assert!(!payable(&mut g, generic(11)), "{counters}");
        if makes == 10 {
            assert!(payable(&mut g, ManaCost::new(0, [2, 2, 2, 2, 2, 0])));
            assert!(!payable(&mut g, ManaCost::new(0, [3, 2, 2, 2, 1, 0])));
        }
    }
}

const FROM_GRAVEYARD: Castings = Castings::only(0);

fn recast(slot: Slot) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: FROM_GRAVEYARD,
    }
}

#[test]
fn mana_that_spends_the_counters_leaves_none_for_the_spell() {
    for (counters, castable) in [(7, false), (8, true)] {
        let mut g = game();
        let engine = g.give(g.me, ENGINE.name, Zone::Battlefield);
        put(&mut g, engine, PLUS, counters);
        let wurm = g.give(g.me, WURM.name, Zone::Graveyard);
        assert_eq!(g.offers_cast(wurm), castable, "{counters}");
        if castable {
            g.pick(recast(wurm));
            assert_eq!(g.s.counters_of(engine, PLUS), 0);
        } else {
            // Two lands pay instead, and the engine's counters stay for the other cost.
            for _ in 0..2 {
                g.give(g.me, LAND.name, Zone::Battlefield);
            }
            assert!(g.offers_cast(wurm));
            g.pick(recast(wurm));
            assert_eq!(g.s.counters_of(engine, PLUS), 4);
        }
        assert_eq!(g.s.object(wurm).zone(), Zone::Stack);
    }
}

#[test]
fn a_picked_creature_with_two_kinds_asks_which_and_the_rest_goes_on() {
    let mut g = game();
    let bears = [0, 1].map(|_| g.give(g.me, BEAR.name, Zone::Battlefield));
    let theirs = g.give(g.them, BEAR.name, Zone::Battlefield);
    put(&mut g, theirs, PLUS, 5);
    put(&mut g, bears[0], PLUS, 1);
    put(&mut g, bears[0], CHARGE, 1);
    put(&mut g, bears[1], CounterKind::Stun, 3);
    for _ in 0..2 {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    let wurm = g.give(g.me, WURM.name, Zone::Graveyard);
    g.pick(recast(wurm));
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::RemoveCountersAmong);
    assert_eq!(d.len(), 2, "only the caster's creatures: {d:?}");
    g.pick_object(bears[0]);
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::RemoveCounterKind);
    assert_eq!(d.about, Bitboard::single(bears[0]));
    g.pick(Opt::Number(CHARGE as u8));
    assert_eq!(g.s.counters_of(bears[0], CHARGE), 0);
    assert_eq!(g.s.counters_of(bears[0], PLUS), 1);
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::RemoveCountersAmong);
    assert_eq!(d.prompt.most, 2);
    g.pick_object(bears[1]);
    g.pick_object(bears[1]);
    assert_eq!(g.s.counters_of(bears[1], CounterKind::Stun), 1);
    assert_eq!(g.s.counters_of(theirs, PLUS), 5);
    assert_eq!(g.current().prompt.purpose, Purpose::Priority);
}

/// In the large layout, three alike tokens are one token stack. Each deals its own damage, so
/// each of two enchantments gives every token as many counters as that token dealt damage.
#[test]
fn each_token_of_a_stack_grows_by_the_damage_it_dealt() {
    use crate::facade::{
        Choice, DecisionKind, Large, Replay, Scratch, Step, TurnStep, apply, next,
    };
    use vellum_kernel::ids::{LargeCardIx, LargeSlot, SlotId as _};
    use vellum_kernel::query::Copiable;
    use vellum_kernel::zone::Place;

    for (enchantments, each) in [(1, 2), (2, 4)] {
        let mut g = game();
        for _ in 0..enchantments {
            g.give(g.me, GROWTH.name, Zone::Battlefield);
        }
        let mut large = g.s.widen();
        let card = g.t.index_of::<LargeCardIx>(&BEAR).unwrap();
        let stack = LargeSlot::pool()
            .find(|&slot| large.object(slot).zone() == Zone::Nowhere)
            .expect("a free slot");
        large
            .make_token_stack(&g.t, stack, g.me, Copiable::of_card(card), 3)
            .unwrap();
        large
            .move_object(&mut Sink::off(), stack, Zone::Battlefield, Place::Top)
            .unwrap();
        large.board().set_sick(stack, false);
        let mut x = Scratch::<Large>::new();
        crate::facade::continuous::layers::refresh(&mut large, &g.t, &mut x.events).unwrap();
        let mut attacked = false;
        loop {
            let d = match next(&mut large, &g.t, &mut x, &mut Replay) {
                Step::Decide(d) => d,
                Step::Over(o) => panic!("the game ended: {o:?}"),
            };
            if large.turn().step() == TurnStep::PostcombatMain && large.stack().is_empty() {
                break;
            }
            let wanted = |opt: Opt<Large>| match d.kind {
                DecisionKind::Attacker if !attacked => opt == Opt::AttackAll(stack),
                DecisionKind::Attacker | DecisionKind::Blocker => opt == Opt::Done,
                _ => true,
            };
            let c = (0..d.len() as u16)
                .map(Choice)
                .find(|&c| d.candidates.option(c).is_some_and(wanted))
                .unwrap_or_else(|| panic!("no such option in {d:?}"));
            attacked |= d.kind == DecisionKind::Attacker;
            apply(&mut large, &g.t, &mut x, &mut Replay, c);
        }
        assert_eq!(large.multiplicity(stack), 3);
        assert_eq!(large.counters_of(stack, PLUS), each, "{enchantments}");
    }
}

/// "Unattach [this Equipment]" is paid as the ability is activated: the Equipment stays on the
/// battlefield attached to nothing, gives the creature nothing any more, and is the one the effect
/// then names. The other Equipment stays on.
#[test]
fn a_cost_unattaches_the_equipment_that_grants_the_ability() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let straps = [0, 1].map(|_| g.give(g.me, STRAP.name, Zone::Battlefield));
    g.give(g.me, LAND.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Battlefield);
    for strap in straps {
        g.s.board().attach(strap, bear);
    }
    let offered = granted(&g.current(), bear);
    assert_eq!(offered.len(), 2, "one for each Equipment");
    let power = g.s.derived(bear).power;
    g.pick(offered[1]);
    assert_eq!(g.s.stack().len(), 1, "the ability is on the stack");
    assert_eq!(
        straps.map(|strap| g.s.object(strap).attachment().is_some()),
        [true, false]
    );
    assert_eq!(g.s.object(straps[1]).zone(), Zone::Battlefield);
    assert_eq!(g.s.derived(bear).power, power - 2);
    assert_eq!(granted(&g.current(), bear).len(), 1, "the other one's");
    resolve(&mut g);
    assert_eq!(g.s.player(g.me).life(), 21);
    assert_eq!(
        straps.map(|strap| g.s.object(strap).zone()),
        [Zone::Battlefield, Zone::Hand]
    );
}

/// The player who controls the creature unattaches an Equipment that another player controls,
/// which goes to its owner's hand.
#[test]
fn a_creature_unattaches_an_equipment_that_another_player_controls() {
    let mut g = game();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let strap = g.give(g.them, STRAP.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Battlefield);
    g.s.board().attach(strap, bear);
    let offered = granted(&g.current(), bear);
    assert_eq!(offered.len(), 1);
    g.pick(offered[0]);
    assert!(g.s.object(strap).attachment().is_none());
    resolve(&mut g);
    assert_eq!(g.s.object(strap).zone(), Zone::Hand);
    assert_eq!(g.s.object(strap).owner(), Some(g.them));
}

/// See CR 601.2h: "Unpayable costs can't be paid." An Equipment that is sacrificed for mana is not
/// there to be unattached, and one whose creature is sacrificed has fallen off already.
#[test]
fn an_equipment_that_a_cost_unattaches_is_not_sacrificed_for_its_mana() {
    for outlet in [FURNACE.name, ALTAR.name] {
        let mut g = game();
        g.give(g.me, outlet, Zone::Battlefield);
        let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
        let strap = g.give(g.me, STRAP.name, Zone::Battlefield);
        g.s.board().attach(strap, bear);
        assert!(granted(&g.current(), bear).is_empty(), "{outlet}");
        g.give(g.me, LAND.name, Zone::Battlefield);
        let offered = granted(&g.current(), bear);
        assert_eq!(offered.len(), 1, "{outlet}");
        g.pick(offered[0]);
        assert_eq!(g.s.object(bear).zone(), Zone::Battlefield, "{outlet}");
        resolve(&mut g);
        assert_eq!(g.s.object(strap).zone(), Zone::Hand, "{outlet}");
    }
}
