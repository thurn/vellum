//! "Counter target spell or ability that targets a permanent you control", whose targets and cost
//! depend on what the spell or ability it targets has chosen (see CR 115.9b), and "target instant
//! spell, sorcery spell, or triggered ability", whose card types describe only the spells.

use vellum_card_names::names::{
    ARC_TRAIL, CRAW_WURM, FLAMETONGUE_KAVU, GRIZZLY_BEARS, ISLAND, LIGHTNING_BOLT, MOUNTAIN,
    NOT_OF_THIS_WORLD, PRODIGAL_SORCERER, SIREN_STORMTAMER, SPIDER_SENSE, ULAMOGS_CRUSHER,
    UNSUMMON,
};

use super::cast::{Game, cast, index_of, object_index};
use crate::facade::card::ObjectAbility;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::{DecisionKind, Decklist, Opt, Profile};

const DECK: &Decklist = &[
    (12, ISLAND),
    (12, MOUNTAIN),
    (1, ARC_TRAIL),
    (1, CRAW_WURM),
    (1, FLAMETONGUE_KAVU),
    (1, GRIZZLY_BEARS),
    (1, LIGHTNING_BOLT),
    (1, NOT_OF_THIS_WORLD),
    (1, PRODIGAL_SORCERER),
    (1, SIREN_STORMTAMER),
    (1, SPIDER_SENSE),
    (1, ULAMOGS_CRUSHER),
    (1, UNSUMMON),
];

/// What a spell or ability of the opponent is aimed at.
#[derive(Clone, Copy)]
enum At {
    Me,
    Object(Slot),
}

/// A game in the opponent's main phase in which I hold `card` and control `lands` Islands.
fn game(card: &str, lands: usize) -> (Game, Slot) {
    let mut g = Game::with(&crate::REAL_CARDS, DECK, Profile::EXACT);
    g.main(g.them);
    for _ in 0..lands {
        g.give(g.me, ISLAND, Zone::Battlefield);
    }
    for _ in 0..4 {
        g.give(g.them, MOUNTAIN, Zone::Battlefield);
    }
    let held = g.give(g.me, card, Zone::Hand);
    (g, held)
}

/// Answers a choice of target with `at`. A sole legal target is chosen without a question.
fn aim(g: &mut Game, at: At) {
    let d = g.current();
    if d.kind == DecisionKind::Priority {
        return;
    }
    let choice = match at {
        At::Me => index_of(&d, Opt::Player(g.me)),
        At::Object(slot) => index_of(&d, Opt::Object(slot)).or_else(|| object_index(&d, slot)),
    };
    g.choose(choice.unwrap_or_else(|| panic!("the target is not offered in {d:?}")));
}

/// The opponent activates Prodigal Sorcerer's "{T}: This creature deals 1 damage to any target."
fn ping(g: &mut Game, at: At) {
    let pinger = g.give(g.them, PRODIGAL_SORCERER, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: pinger,
        ability: ObjectAbility::own(0),
    });
    aim(g, at);
    pass_from(g, |g| g.them);
}

fn bolt(g: &mut Game, at: At) {
    let bolt = g.give(g.them, LIGHTNING_BOLT, Zone::Hand);
    g.pick(cast(bolt));
    aim(g, at);
    pass_from(g, |g| g.them);
}

/// The player `who` names, who has priority, passes.
fn pass_from(g: &mut Game, who: fn(&Game) -> Seat) {
    let player = who(g);
    let d = g.current();
    assert_eq!((d.kind, d.player), (DecisionKind::Priority, player));
    g.choose(index_of(&d, Opt::Pass).expect("a pass"));
}

fn untapped(g: &Game) -> usize {
    crate::fixture_slots(g.s.in_zone(Zone::Battlefield))
        .filter(|&slot| {
            g.s.controller(slot) == g.me
                && g.s.definition_name(&g.t, slot) == ISLAND
                && !g.s.object(slot).is_tapped()
        })
        .count()
}

#[test]
fn an_ability_that_targets_your_permanent_is_countered_and_one_that_targets_you_is_not() {
    let (mut g, held) = game(NOT_OF_THIS_WORLD, 7);
    let bears = g.give(g.me, GRIZZLY_BEARS, Zone::Battlefield);
    ping(&mut g, At::Object(bears));
    assert!(g.offers_cast(held));
    g.pick(cast(held));
    assert_eq!(untapped(&g), 0, "it costs {{7}}");
    g.pass_both();
    assert!(g.s.stack().is_empty());
    assert_eq!(g.s.object(bears).damage(), 0);

    let (mut g, held) = game(NOT_OF_THIS_WORLD, 7);
    g.give(g.me, GRIZZLY_BEARS, Zone::Battlefield);
    ping(&mut g, At::Me);
    assert!(!g.offers_cast(held));
}

#[test]
fn it_costs_nothing_for_a_spell_or_ability_that_targets_your_creature_of_power_seven() {
    for aimed in [bolt, ping] {
        let (mut g, held) = game(NOT_OF_THIS_WORLD, 0);
        let crusher = g.give(g.me, ULAMOGS_CRUSHER, Zone::Battlefield);
        aimed(&mut g, At::Object(crusher));
        assert!(g.offers_cast(held));
        g.pick(cast(held));
        g.pass_both();
        assert!(g.s.stack().is_empty());
        assert_eq!(g.s.object(crusher).damage(), 0);

        // Power 6, and an opponent's creature of power 8.
        let (mut g, held) = game(NOT_OF_THIS_WORLD, 6);
        let wurm = g.give(g.me, CRAW_WURM, Zone::Battlefield);
        aimed(&mut g, At::Object(wurm));
        assert!(!g.offers_cast(held));
        let (mut g, held) = game(NOT_OF_THIS_WORLD, 7);
        let theirs = g.give(g.them, ULAMOGS_CRUSHER, Zone::Battlefield);
        aimed(&mut g, At::Object(theirs));
        assert!(!g.offers_cast(held));
    }
}

/// The card's ruling (2010-06-15): "The spell or ability you target with Not of This World may have
/// any number of targets, as long as one of them is a permanent you control."
#[test]
fn one_of_two_targets_is_enough() {
    let (mut g, held) = game(NOT_OF_THIS_WORLD, 0);
    let crusher = g.give(g.me, ULAMOGS_CRUSHER, Zone::Battlefield);
    let trail = g.give(g.them, ARC_TRAIL, Zone::Hand);
    g.pick(cast(trail));
    aim(&mut g, At::Me);
    aim(&mut g, At::Object(crusher));
    pass_from(&mut g, |g| g.them);
    assert!(g.offers_cast(held));
    g.pick(cast(held));
    g.pass_both();
    assert_eq!(g.s.object(trail).zone(), Zone::Graveyard);
    assert_eq!(g.s.player(g.me).life(), 20);
}

#[test]
fn a_permanent_that_leaves_first_makes_the_target_illegal() {
    for aimed in [bolt, ping] {
        let (mut g, held) = game(NOT_OF_THIS_WORLD, 1);
        let crusher = g.give(g.me, ULAMOGS_CRUSHER, Zone::Battlefield);
        let unsummon = g.give(g.me, UNSUMMON, Zone::Hand);
        aimed(&mut g, At::Object(crusher));
        g.pick(cast(held));
        g.pick(cast(unsummon));
        aim(&mut g, At::Object(crusher));
        g.pass_both();
        assert_eq!(g.s.object(crusher).zone(), Zone::Hand);
        assert_eq!(g.s.stack().len(), 2);
        // It doesn't resolve, and what it targeted is still there.
        g.pass_both();
        assert_eq!(g.s.object(held).zone(), Zone::Graveyard);
        assert_eq!(g.s.stack().len(), 1);
    }
}

#[test]
fn card_types_of_a_spell_or_triggered_ability_are_those_of_the_spell() {
    // Flametongue Kavu: "When this creature enters, it deals 4 damage to target creature."
    let (mut g, held) = game(SPIDER_SENSE, 2);
    let bears = g.give(g.me, GRIZZLY_BEARS, Zone::Battlefield);
    let kavu = g.give(g.them, FLAMETONGUE_KAVU, Zone::Hand);
    g.pick(cast(kavu));
    pass_from(&mut g, |g| g.them);
    assert!(!g.offers_cast(held), "a creature spell");
    pass_from(&mut g, |g| g.me);
    aim(&mut g, At::Object(bears));
    pass_from(&mut g, |g| g.them);
    assert!(g.offers_cast(held), "a creature's triggered ability");
    g.pick(cast(held));
    g.pass_both();
    assert!(g.s.stack().is_empty());
    assert_eq!(g.s.object(bears).zone(), Zone::Battlefield);

    let (mut g, held) = game(SPIDER_SENSE, 2);
    ping(&mut g, At::Me);
    assert!(!g.offers_cast(held), "an activated ability");
}

/// Siren Stormtamer: "{U}, Sacrifice this creature: Counter target spell or ability that targets you
/// or a creature you control."
#[test]
fn an_ability_that_targets_an_opponents_creature_is_no_target_for_one_that_protects_yours() {
    for mine in [true, false] {
        let (mut g, _) = game(UNSUMMON, 1);
        let siren = g.give(g.me, SIREN_STORMTAMER, Zone::Battlefield);
        let bears = g.give(g.them, GRIZZLY_BEARS, Zone::Battlefield);
        ping(&mut g, if mine { At::Me } else { At::Object(bears) });
        let counters = Opt::Activate {
            slot: siren,
            ability: ObjectAbility::own(0),
        };
        assert_eq!(index_of(&g.current(), counters).is_some(), mine);
    }
}
