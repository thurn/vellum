//! Mana abilities that other players have a part in: one that any player may activate
//! ([`Ability::any_player`]), and one whose mana any player may pay to stop
//! ([`Ability::mana_unless`]). And one whose mana is one more than the counters it removes.

use vellum_card::effect::build::{add_mana, gain_life, permanents, unless_any, you};
use vellum_card::{
    Amount, Condition, CostPart, CounterKind, Effect, LayerSpec, ManaCost, Modification, Players,
    Subject, Subtype, Term, Trigger, TurnPoint, card, mana,
};

use crate::cast::{Game, cast, index_of};
use crate::facade::card::{
    Ability, AbilityIx, CardDef, Cost, Face, ManaColor, ManaSet, ObjectAbility, Purpose, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::profile::Payment;
use crate::facade::state::{TurnStep, Zone};
use crate::facade::table::Capability;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, PlayerSet, Profile};

const CHARGE: CounterKind = CounterKind::Charge;

/// "Remove a charge counter from this enchantment: Add {C}. Any player may activate this ability but
/// only during their turn before the end step."
static CACHE: CardDef = card(
    "Test Cache",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::remove(CHARGE)]),
            ManaSet::one(ManaColor::Colorless),
        )
        .any_player()
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::BeforeStep(TurnStep::End),
        })],
        ..Face::EMPTY
    }],
);

static UNLESS_PAID: Effect = unless_any(
    &add_mana(you(), ManaSet::any_color(1)),
    Players::EachPlayer,
    Cost::mana(mana("{1}")),
);
/// "{T}: Choose a color. Add one mana of that color unless any player pays {1}. Activate only as an
/// instant."
static CAVE: CardDef = card(
    "Test Cave",
    &[Face {
        types: Types::LAND,
        abilities: &[Ability::mana_then(Cost::TAP, &UNLESS_PAID).as_an_instant()],
        ..Face::EMPTY
    }],
);
/// "{T}, Remove X charge counters from this artifact: Add an amount of {C} equal to X plus one."
static TOY: CardDef = card(
    "Test Toy",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana_of(
            Cost::of_parts(&[CostPart::TAP, CostPart::remove_x(CHARGE)]),
            &[Term::counted(
                ManaColor::Colorless,
                Amount::Plus(1, &Amount::X),
            )],
        )],
        ..Face::EMPTY
    }],
);
static WASTE: CardDef = card(
    "Test Waste",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])],
);
/// "Whenever a player taps a land for mana, you gain 1 life."
static WATCHER: CardDef = card(
    "Test Watcher",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::triggered(&Trigger::tapped_for_mana(
            Subject::A(Filter::Types(Types::LAND)),
            Players::EachPlayer,
        ))
        .effect(&gain_life(you(), 1))],
        ..Face::EMPTY
    }],
);

const fn sorcery(cost: ManaCost) -> Face {
    Face {
        types: Types::SORCERY,
        cost,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}
/// "Each land is a Swamp in addition to its other land types."
static TOMB: CardDef = card(
    "Test Tomb",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Types(Types::LAND)),
            condition: None,
            modifications: &[Modification::AddSubtype(Subtype::Swamp)],
        })],
        ..Face::EMPTY
    }],
);
static ONE: CardDef = card("Test One", &[sorcery(mana("{1}"))]);
static TWO: CardDef = card("Test Two", &[sorcery(mana("{2}"))]);
static THREE: CardDef = card("Test Three", &[sorcery(mana("{3}"))]);
static FOUR: CardDef = card("Test Four", &[sorcery(mana("{4}"))]);

static CARDS: CardTable = CardTable::new(&[
    &CACHE, &CAVE, &TOY, &WASTE, &WATCHER, &TOMB, &ONE, &TWO, &THREE, &FOUR,
]);
const DECK: &Decklist = &[
    (4, "Test Cache"),
    (4, "Test Cave"),
    (4, "Test Toy"),
    (24, "Test Waste"),
    (4, "Test Watcher"),
    (4, "Test Tomb"),
    (4, "Test One"),
    (4, "Test Two"),
    (4, "Test Three"),
    (4, "Test Four"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn activate(slot: Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    }
}

/// Answers the open decision with `opt`. [`Game::pick`] would first pass a priority at which there is
/// nothing to do but tap for mana.
pub(super) fn take(g: &mut Game, opt: Opt) {
    let d = g.current();
    let choice = index_of(&d, opt).unwrap_or_else(|| panic!("{opt:?} not offered in {d:?}"));
    g.choose(choice);
}

/// `player`'s permanent `name` with `n` charge counters.
fn charged(g: &mut Game, player: Seat, name: &str, n: u8) -> Slot {
    let slot = g.give(player, name, Zone::Battlefield);
    g.s.board().set_counters(slot, CHARGE, n).unwrap();
    slot
}

fn charges(g: &Game, slot: Slot) -> u8 {
    g.s.counters_of(slot, CHARGE)
}

fn colorless(g: &Game, player: Seat) -> u8 {
    g.s.player(player).mana()[ManaColor::Colorless]
}

/// Each counter pays once, for the player whose turn it is, whoever controls the permanent.
#[test]
fn any_player_pays_with_the_counters_on_their_own_turn() {
    for mine in [true, false] {
        let mut g = game();
        let owner = if mine { g.me } else { g.them };
        let cache = charged(&mut g, owner, CACHE.name, 2);
        for player in [g.me, g.them] {
            g.main(player);
            let three = g.give(player, THREE.name, Zone::Hand);
            assert!(!g.offers_cast(three), "two counters are two mana");
        }
        let (me, them) = (g.me, g.them);
        g.main(them);
        let two = g.give(them, TWO.name, Zone::Hand);
        assert!(g.offers_cast(two));
        g.pick(cast(two));
        assert_eq!(g.s.object(two).zone(), Zone::Stack);
        assert_eq!(charges(&g, cache), 0);
        assert_eq!([colorless(&g, me), colorless(&g, them)], [0, 0]);
    }
}

/// "Only during their turn before the end step" is about the player who activates it.
#[test]
fn it_waits_for_the_turn_of_the_player_who_activates_it() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let cache = charged(&mut g, me, CACHE.name, 3);
    g.s.set_profile(Profile {
        payment: Payment::Manual,
        taps_mana: PlayerSet::only(me).union(PlayerSet::only(them)),
        ..Profile::EXACT
    });
    let offered = |g: &mut Game, active: Seat, step, player: Seat| {
        g.at(active, step);
        g.s.board().set_priority(player);
        let d = g.current();
        assert_eq!((d.kind, d.player), (DecisionKind::Priority, player));
        index_of(&d, activate(cache)).is_some()
    };
    for (active, other) in [(me, them), (them, me)] {
        assert!(offered(&mut g, active, TurnStep::PrecombatMain, active));
        assert!(!offered(&mut g, active, TurnStep::PrecombatMain, other));
        assert!(!offered(&mut g, active, TurnStep::End, active));
        g.main(active);
        take(&mut g, activate(cache));
        assert_eq!(colorless(&g, active), 1);
    }
    assert_eq!(charges(&g, cache), 1);
}

/// By hand, the mana of another player's permanent is one of the steps of the payment.
#[test]
fn another_players_counter_pays_by_hand() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let cache = charged(&mut g, me, CACHE.name, 1);
    g.give(them, WASTE.name, Zone::Battlefield);
    g.main(them);
    let two = g.give(them, TWO.name, Zone::Hand);
    g.s.set_profile(Profile {
        payment: Payment::Manual,
        ..Profile::EXACT
    });
    g.pick(cast(two));
    for _ in 0..6 {
        if g.current().kind == DecisionKind::Priority {
            break;
        }
        g.choose(Choice(0));
    }
    assert_eq!(g.s.object(two).zone(), Zone::Stack);
    assert_eq!(charges(&g, cache), 0);
}

#[test]
fn a_game_without_such_an_ability_looks_for_none() {
    static PLAIN: CardTable = CardTable::new(&[&WASTE, &ONE]);
    let g = Game::with(
        &PLAIN,
        &[(30, "Test Waste"), (30, "Test One")],
        Profile::EXACT,
    );
    assert!(!g.t.can(Capability::OpponentsActivate));
    assert!(!g.t.can(Capability::ManaReplacementOrder));
    assert!(game().t.can(Capability::OpponentsActivate));
}

/// The color comes first, then each player in turn order is asked, and nothing uses the stack.
#[test]
fn the_mana_is_added_unless_a_player_pays() {
    for payer in [None, Some(0), Some(1)] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        let cave = g.give(me, CAVE.name, Zone::Battlefield);
        let watcher = g.give(me, WATCHER.name, Zone::Battlefield);
        let wastes = [me, them].map(|player| g.give(player, WASTE.name, Zone::Battlefield));
        take(&mut g, activate(cave));
        let d = g.current();
        assert_eq!(
            (d.prompt.purpose, d.player, d.len()),
            (Purpose::ManaColor, me, 5)
        );
        g.choose(Choice(ManaColor::Red.index() as u16));
        for (i, player) in [me, them].into_iter().enumerate() {
            let d = g.current();
            assert_eq!((d.prompt.purpose, d.player), (Purpose::UnlessPays, player));
            assert!(g.s.stack().is_empty());
            if payer == Some(i) {
                take(&mut g, Opt::Yes);
                break;
            }
            take(&mut g, Opt::No);
        }
        let d = g.current();
        assert_eq!((d.kind, d.player), (DecisionKind::Priority, me), "{d:?}");
        let red = g.s.player(me).mana()[ManaColor::Red];
        assert_eq!(red, u8::from(payer.is_none()));
        assert!(g.s.object(cave).is_tapped());
        for (i, waste) in wastes.into_iter().enumerate() {
            assert_eq!(g.s.object(waste).is_tapped(), payer == Some(i));
        }
        // "Is tapped for mana" asks for mana: the Cave makes some only where nobody paid, and the
        // land that paid makes its own (see CR 106.12a).
        let of_watcher = (g.s.stack().iter())
            .filter(|e| e.object().is_some_and(|o| o.slot == watcher))
            .count();
        assert_eq!(of_watcher, 1);
    }
}

/// With no other mana, nobody is asked, as nobody could pay.
#[test]
fn nobody_who_cannot_pay_is_asked() {
    let mut g = game();
    let me = g.me;
    let cave = g.give(me, CAVE.name, Zone::Battlefield);
    take(&mut g, activate(cave));
    g.choose(Choice(ManaColor::Green.index() as u16));
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(g.s.player(me).mana()[ManaColor::Green], 1);
}

/// No payment counts on mana that a player may stop.
#[test]
fn it_pays_for_nothing_by_itself() {
    let mut g = game();
    let me = g.me;
    g.give(me, CAVE.name, Zone::Battlefield);
    let one = g.give(me, ONE.name, Zone::Hand);
    assert!(!g.offers_cast(one));
}

/// As a Swamp too, it pays with the mana of that type, and never by the ability that asks players to
/// pay, which its controller activates only at priority.
#[test]
fn as_a_swamp_it_pays_without_asking_anyone() {
    for payment in [Payment::KeepMostPayable, Payment::Manual] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        g.give(me, TOMB.name, Zone::Battlefield);
        let cave = g.give(me, CAVE.name, Zone::Battlefield);
        g.give(them, WASTE.name, Zone::Battlefield);
        let one = g.give(me, ONE.name, Zone::Hand);
        g.s.set_profile(Profile {
            payment,
            ..Profile::EXACT
        });
        g.pick(cast(one));
        for _ in 0..4 {
            let d = g.current();
            if d.kind == DecisionKind::Priority {
                break;
            }
            assert_eq!(d.player, me, "{d:?}");
            assert_ne!(d.prompt.purpose, Purpose::UnlessPays);
            g.choose(Choice(0));
        }
        assert_eq!(g.s.object(one).zone(), Zone::Stack);
        assert!(g.s.object(cave).is_tapped());
    }
}

/// Removing no counters is legal, and makes one mana (CR 107.3).
#[test]
fn it_makes_one_more_mana_than_the_counters_it_removes() {
    for (n, castable) in [(0, [true, false, false]), (2, [true, true, true])] {
        let mut g = game();
        let me = g.me;
        charged(&mut g, me, TOY.name, n);
        for (name, castable) in [ONE.name, TWO.name, THREE.name].into_iter().zip(castable) {
            let spell = g.give(me, name, Zone::Hand);
            assert_eq!(g.offers_cast(spell), castable, "{name} with {n}");
        }
        let four = g.give(me, FOUR.name, Zone::Hand);
        assert!(!g.offers_cast(four));
    }
    // A payment removes as few as it needs.
    let mut g = game();
    let me = g.me;
    let toy = charged(&mut g, me, TOY.name, 2);
    let two = g.give(me, TWO.name, Zone::Hand);
    g.pick(cast(two));
    assert_eq!(g.s.object(two).zone(), Zone::Stack);
    assert_eq!(charges(&g, toy), 1);
}

#[test]
fn its_controller_may_say_that_it_removes_none() {
    let mut g = game();
    let me = g.me;
    let toy = charged(&mut g, me, TOY.name, 2);
    g.s.set_profile(Profile {
        payment: Payment::Manual,
        taps_mana: PlayerSet::only(me),
        ..Profile::EXACT
    });
    take(&mut g, activate(toy));
    let d = g.current();
    assert_eq!((d.prompt.purpose, d.len()), (Purpose::X, 3));
    take(&mut g, Opt::Number(0));
    assert_eq!(colorless(&g, me), 1);
    assert_eq!(charges(&g, toy), 2);
}

/// Two permanents whose shared counter-based mana abilities together exceed `u8::MAX` uses
/// do not overflow when the rich mana walk sums available free activations.
#[test]
fn free_avail_does_not_overflow_past_255_counters() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    charged(&mut g, me, CACHE.name, 200);
    charged(&mut g, me, CACHE.name, 200);
    g.main(them);
    let two = g.give(them, TWO.name, Zone::Hand);
    assert!(g.offers_cast(two));
    g.pick(cast(two));
    assert_eq!(g.s.object(two).zone(), Zone::Stack);
}
