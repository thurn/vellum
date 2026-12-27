//! "This gets +1/+1 for each unspent green mana you have" ([`Amount::UnspentManaOf`]), with test-only
//! cards: the layers count one color of its controller's mana (see CR 106.4 and CR 613.4c), whatever
//! restricts it, as it is added and spent.

use vellum_card::prelude::*;
use vellum_card::{AlsoPays, ManaRestriction, ZoneSet};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{CardTable, Decklist, Profile};

const GREEN: Amount = Amount::UnspentManaOf(Players::You, ManaColor::Green);

/// {0} 1/1 with "You don't lose unspent green mana as steps and phases end." and "This gets +1/+1
/// for each unspent green mana you have."
static LOCUS: CardDef = card(
    "Test Locus",
    &[Face {
        has_mana_cost: true,
        ..Face::EMPTY
    }
    .types(Types::CREATURE)
    .power_toughness(1, 1)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::keeps_unspent_mana(ManaColor::Green)),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::plus_pt_by(&GREEN, &GREEN)],
        }),
    ])],
);
static CREATURES_ONLY: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::CREATURE),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};
/// "{T}: Add {G}. Spend this mana only to cast a creature spell."
static GROVE: CardDef = card(
    "Test Grove",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Green)).spent_only(&CREATURES_ONLY)
        ])],
);
/// {G}{G} sorcery: "You gain 1 life."
static SPELL: CardDef = card(
    "Test Spell",
    &[Face {
        has_mana_cost: true,
        ..Face::EMPTY.cost(ManaCost::new(0, [0, 0, 0, 0, 2, 0]))
    }
    .types(Types::SORCERY)
    .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);
static CARDS: CardTable = CardTable::new(&[&LAND, &LOCUS, &GROVE, &SPELL]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (3, LOCUS.name),
    (3, GROVE.name),
    (4, SPELL.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn add(g: &mut Game, player: Seat, color: ManaColor, amount: i32) {
    g.s.add_mana(player, None, color, amount.try_into().unwrap())
        .unwrap();
}

/// The creature's power and toughness.
fn pt(g: &mut Game, slot: Slot) -> (i64, i64) {
    g.current();
    let derived = g.s.derived(slot);
    (derived.power.into(), derived.toughness.into())
}

#[test]
fn only_its_controllers_green_mana_counts() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let mine = g.give(me, LOCUS.name, Zone::Battlefield);
    let theirs = g.give(them, LOCUS.name, Zone::Battlefield);
    add(&mut g, me, ManaColor::Green, 2);
    add(&mut g, me, ManaColor::Red, 5);
    assert_eq!(pt(&mut g, mine), (3, 3));
    assert_eq!(pt(&mut g, theirs), (1, 1), "an opponent's mana");
    add(&mut g, them, ManaColor::Green, 3);
    assert_eq!((pt(&mut g, mine), pt(&mut g, theirs)), ((3, 3), (4, 4)));
}

#[test]
fn mana_for_creature_spells_alone_counts() {
    let mut g = game();
    let locus = g.give(g.me, LOCUS.name, Zone::Battlefield);
    let grove = g.give(g.me, GROVE.name, Zone::Battlefield);
    g.current();
    let grove = g.s.permanent_at(grove).unwrap();
    let (s, t, sink) = (&mut g.s, &g.t, &mut g.x.events);
    crate::facade::mana::activate(s, t, sink, grove, ManaColor::Green).unwrap();
    assert_eq!(g.s.player(g.me).remembered_mana().len(), 1);
    assert_eq!(pt(&mut g, locus), (2, 2));
}

/// The mana a payment spends is gone as soon as the spell is cast, and damage that the larger
/// creature survived then destroys it.
#[test]
fn a_payment_shrinks_it_at_once() {
    let mut g = game();
    let locus = g.give(g.me, LOCUS.name, Zone::Battlefield);
    let who = g.me;
    add(&mut g, who, ManaColor::Green, 3);
    assert_eq!(pt(&mut g, locus), (4, 4));
    let spell = g.give(g.me, SPELL.name, Zone::Hand);
    g.pick(cast(spell));
    assert_eq!(g.s.stack().len(), 1);
    assert_eq!(pt(&mut g, locus), (2, 2));
    g.pass_both();

    let who = g.me;
    add(&mut g, who, ManaColor::Green, 2);
    g.s.board().set_damage(locus, 3);
    assert_eq!(pt(&mut g, locus), (4, 4));
    let spell = g.give(g.me, SPELL.name, Zone::Hand);
    g.pick(cast(spell));
    g.decide();
    assert_eq!(g.s.object(locus).zone(), Zone::Graveyard);
}

/// Its controller keeps the mana from step to step, and loses it as the first step ends without the
/// creature.
#[test]
fn the_mana_is_kept_while_it_is_on_the_battlefield() {
    let mut g = game();
    let locus = g.give(g.me, LOCUS.name, Zone::Battlefield);
    let who = g.me;
    add(&mut g, who, ManaColor::Green, 2);
    let who = g.me;
    add(&mut g, who, ManaColor::Red, 2);
    let step = |g: &mut Game| {
        let before = g.s.turn().step();
        while g.s.turn().step() == before {
            g.decide();
            g.choose(crate::facade::Choice(0));
        }
    };
    step(&mut g);
    assert_ne!(g.s.turn().step(), TurnStep::PrecombatMain);
    assert_eq!(pt(&mut g, locus), (3, 3));
    assert_eq!(g.s.player(g.me).unspent_mana(), 2, "the red mana is lost");
    g.s.board().place(locus, Zone::Graveyard).unwrap();
    step(&mut g);
    assert_eq!(g.s.player(g.me).unspent_mana(), 0);
}

/// A creature that another player gains control of counts that player's mana.
#[test]
fn it_reads_the_mana_of_who_controls_it_now() {
    let mut g = game();
    let locus = g.give(g.me, LOCUS.name, Zone::Battlefield);
    let who = g.me;
    add(&mut g, who, ManaColor::Green, 2);
    let who = g.them;
    add(&mut g, who, ManaColor::Green, 4);
    assert_eq!(pt(&mut g, locus), (3, 3));
    g.s.board().set_controller(locus, g.them);
    assert_eq!(pt(&mut g, locus), (5, 5));
}
