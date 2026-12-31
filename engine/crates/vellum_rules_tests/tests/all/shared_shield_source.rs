//! "Prevent the next 3 damage that a source of your choice would deal to you and/or permanents you
//! control this turn. If damage is prevented this way, this deals that much damage to any target"
//! ([`prevent_next_to_yours_from_chosen_source_then`]), with test-only cards: one shield against one
//! source (see CR 609.7a and CR 615.7), and what its spell deals (see CR 615.5).

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::ObjectAbility;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};

static BEAR: CardDef = card(
    "Test Bear",
    &[FREE.types(Types::CREATURE).power_toughness(2, 9)],
);
/// An artifact with "{0}: This deals 2 damage to any target.", "{0}: This deals 4 damage to any
/// target.", "{0}: This deals 2 damage to any target. The damage can't be prevented." and "{0}: This
/// deals 2 damage to each player and each creature."
static PINGER: CardDef = card(
    "Test Pinger",
    &[FREE.types(Types::ARTIFACT).abilities(&[
        Ability::activated(Cost::NONE)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
        Ability::activated(Cost::NONE)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(4)),
        Ability::activated(Cost::NONE)
            .target(&TargetSpec::any_target())
            .effect(&deal_unpreventable_damage_to_any_target(2)),
        Ability::activated(Cost::NONE).effect(&Effect::DealDamage {
            to: Recipients::Both(
                Players::EachPlayer,
                Objects::All {
                    zone: vellum_card::Zone::Battlefield,
                    filter: Filter::Types(Types::CREATURE),
                },
            ),
            amount: Amount::Fixed(2),
        }),
    ])],
);
/// A creature with "When this enters, it deals 2 damage to each opponent."
static STINGER: CardDef = card(
    "Test Stinger",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[
            Ability::triggered(&Trigger::ENTERS).effect(&deal_damage_to(Players::EachOpponent, 2))
        ])],
);
static TRAP: CardDef = card(
    "Test Trap",
    &[FREE.types(Types::INSTANT).abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_to_yours_from_chosen_source_then(3, 1)),
        Ability::replacing(&Replacement::IF_PREVENTED).effect(&deals_prevented_damage_to_target()),
    ])],
);
static TWIN: CardDef = card(
    "Test Twin",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&copy_spell_keeping_targets(target()))])],
);
static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &PINGER, &STINGER, &TRAP, &TWIN]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (3, BEAR.name),
    (2, PINGER.name),
    (2, STINGER.name),
    (3, TRAP.name),
    (2, TWIN.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// The player with priority uses the ability at `ability` of `pinger`, and it resolves. Any question
/// is answered with the first option.
fn ping(g: &mut Game, pinger: Slot, ability: u8, at: Option<Opt>) {
    g.pick(Opt::Activate {
        slot: pinger,
        ability: ObjectAbility::own(ability),
    });
    if let Some(at) = at {
        g.pick(at);
    }
    settle(g);
}

/// Passes priority and answers every question with its first option until the stack is empty.
fn settle(g: &mut Game) {
    while !g.s.stack().is_empty() || g.is_paused() || !g.s.triggers().is_empty() {
        g.current();
        g.choose(Choice(0));
    }
}

/// `player` casts a trap at `at`, and names `source` as it resolves.
fn trap(g: &mut Game, player: Seat, at: Opt, source: Slot) -> Slot {
    let spell = g.give(player, TRAP.name, Zone::Hand);
    g.pick(cast(spell));
    g.pick(at);
    g.pass_both();
    g.pick_object(source);
    spell
}

fn life(g: &Game, player: Seat) -> i64 {
    i64::from(g.s.player(player).life())
}

fn damage(g: &Game, creature: Slot) -> u64 {
    g.s.object(creature).damage().into()
}

#[test]
fn only_the_chosen_source_is_prevented_and_its_hits_share_the_shield() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let chosen = g.give(me, PINGER.name, Zone::Battlefield);
    let other = g.give(me, PINGER.name, Zone::Battlefield);
    let mine = g.give(me, BEAR.name, Zone::Battlefield);
    let theirs = g.give(them, BEAR.name, Zone::Battlefield);
    trap(&mut g, me, Opt::Player(them), chosen);
    ping(&mut g, other, 0, Some(Opt::Player(me)));
    assert_eq!((life(&g, me), life(&g, them)), (18, 20), "another source");
    ping(&mut g, chosen, 0, Some(Opt::Object(theirs)));
    assert_eq!((damage(&g, theirs), life(&g, them)), (2, 20), "not yours");
    ping(&mut g, chosen, 0, Some(Opt::Object(mine)));
    assert_eq!((damage(&g, mine), life(&g, them)), (0, 18), "2 of the 3");
    ping(&mut g, chosen, 0, Some(Opt::Player(me)));
    assert_eq!((life(&g, me), life(&g, them)), (17, 17), "the last 1");
    ping(&mut g, chosen, 0, Some(Opt::Player(me)));
    assert_eq!((life(&g, me), life(&g, them)), (15, 17), "none is left");
}

#[test]
fn a_larger_hit_deals_the_rest_and_an_unpreventable_one_uses_nothing() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let pinger = g.give(me, PINGER.name, Zone::Battlefield);
    let theirs = g.give(them, BEAR.name, Zone::Battlefield);
    trap(&mut g, me, Opt::Object(theirs), pinger);
    ping(&mut g, pinger, 2, Some(Opt::Player(me)));
    assert_eq!((life(&g, me), damage(&g, theirs)), (18, 0), "unpreventable");
    ping(&mut g, pinger, 1, Some(Opt::Player(me)));
    assert_eq!((life(&g, me), damage(&g, theirs)), (17, 3));
}

/// One source that damages the player and their creature at the same time uses up one shield of 3, not
/// one for each, and they choose which of the 4 damage it prevents (see CR 615.7).
#[test]
fn damage_to_you_and_your_creature_at_once_shares_the_shield() {
    for prevented in [1, 2] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        let pinger = g.give(them, PINGER.name, Zone::Battlefield);
        let mine = g.give(me, BEAR.name, Zone::Battlefield);
        let theirs = g.give(them, BEAR.name, Zone::Battlefield);
        trap(&mut g, me, Opt::Object(theirs), pinger);
        g.main(them);
        g.pick(Opt::Activate {
            slot: pinger,
            ability: ObjectAbility::own(3),
        });
        g.pass_both();
        let d = g.current();
        assert_eq!((d.player, d.about.sole()), (me, Some(mine)));
        assert_eq!(d.len(), 2, "1 or 2 of the creature's damage");
        g.pick(Opt::Number(prevented));
        assert_eq!(damage(&g, mine), u64::from(2 - prevented));
        assert_eq!(life(&g, me), 20 - i64::from(prevented - 1));
        assert_eq!(life(&g, them), 18);
        assert_eq!(damage(&g, theirs), 2 + 3);
    }
}

#[test]
fn a_target_that_has_left_is_dealt_nothing_and_the_damage_is_prevented() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let pinger = g.give(me, PINGER.name, Zone::Battlefield);
    let theirs = g.give(them, BEAR.name, Zone::Battlefield);
    trap(&mut g, me, Opt::Object(theirs), pinger);
    g.s.board().place(theirs, Zone::Graveyard).unwrap();
    ping(&mut g, pinger, 1, Some(Opt::Player(me)));
    assert_eq!((life(&g, me), life(&g, them)), (19, 20));
}

/// A target that is illegal as the spell resolves is its only one, so nothing begins (see
/// CR 608.2b).
#[test]
fn an_illegal_target_leaves_no_shield() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let pinger = g.give(me, PINGER.name, Zone::Battlefield);
    let theirs = g.give(them, BEAR.name, Zone::Battlefield);
    let spell = g.give(me, TRAP.name, Zone::Hand);
    g.pick(cast(spell));
    g.pick(Opt::Object(theirs));
    g.s.board().place(theirs, Zone::Graveyard).unwrap();
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::Priority);
    ping(&mut g, pinger, 0, Some(Opt::Player(me)));
    assert_eq!((life(&g, me), life(&g, them)), (18, 20));
}

/// "Prevention effects that apply to damage from a permanent spell on the stack continue to apply to
/// damage from the permanent that spell becomes" (see CR 400.7c), whoever the target is.
#[test]
fn a_creature_spell_chosen_as_the_source_becomes_a_permanent() {
    for at_a_player in [false, true] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        let bear = g.give(me, BEAR.name, Zone::Battlefield);
        let stinger = g.give(me, STINGER.name, Zone::Hand);
        g.pick(cast(stinger));
        g.current();
        g.choose(Choice(0));
        let at = if at_a_player {
            Opt::Player(me)
        } else {
            Opt::Object(bear)
        };
        trap(&mut g, them, at, stinger);
        settle(&mut g);
        assert_eq!(g.s.object(stinger).zone(), Zone::Battlefield);
        let dealt = if at_a_player {
            20 - life(&g, me)
        } else {
            damage(&g, bear) as i64
        };
        assert_eq!((life(&g, them), dealt), (20, 2), "{at_a_player}");
    }
}

#[test]
fn a_copy_and_the_spell_each_make_a_shield_against_the_same_source() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let pinger = g.give(me, PINGER.name, Zone::Battlefield);
    let spell = g.give(me, TRAP.name, Zone::Hand);
    g.pick(cast(spell));
    g.pick(Opt::Player(them));
    let twin = g.give(me, TWIN.name, Zone::Hand);
    // The spell is the only target, so nobody is asked.
    g.pick(cast(twin));
    g.pass_both();
    for _ in 0..2 {
        g.pass_both();
        g.pick_object(pinger);
    }
    ping(&mut g, pinger, 1, Some(Opt::Player(me)));
    assert_eq!((life(&g, me), life(&g, them)), (20, 16));
    ping(&mut g, pinger, 1, Some(Opt::Player(me)));
    assert_eq!((life(&g, me), life(&g, them)), (18, 14), "2 of the 6");
}
