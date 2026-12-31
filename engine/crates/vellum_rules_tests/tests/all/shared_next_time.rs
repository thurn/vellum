//! "The next time a source of your choice would deal damage to you and/or creatures you control this
//! turn, prevent that damage. If damage from a black source is prevented this way, you gain that much
//! life" ([`prevent_next_time_to_yours`]), with test-only cards: one shield over all of them (see
//! CR 615.8), and one gain of life for all that it prevents (see CR 615.5).

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::ObjectAbility;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Decklist, Opt, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};

static BEAR: CardDef = card(
    "Test Bear",
    &[FREE.types(Types::CREATURE).power_toughness(2, 9)],
);
const BLAST: &[Ability] = &[
    Ability::activated(Cost::NONE).effect(&Effect::DealDamage {
        to: Recipients::Both(
            Players::EachPlayer,
            Objects::All {
                zone: vellum_card::Zone::Battlefield,
                filter: Filter::Not(&Filter::Types(Types::LAND)),
            },
        ),
        amount: Amount::Fixed(2),
    }),
    Ability::activated(Cost::NONE)
        .target(&TargetSpec::any_target())
        .effect(&deal_unpreventable_damage_to_any_target(1)),
];
/// An artifact with "{0}: This deals 2 damage to each player and each nonland permanent." and "{0}: This
/// deals 1 damage to any target. The damage can't be prevented."
static BLACK: CardDef = card(
    "Test Black Blaster",
    &[Face {
        colors: Colors::BLACK,
        ..FREE.types(Types::ARTIFACT).abilities(BLAST)
    }],
);
/// [`BLACK`] without a color.
static GRAY: CardDef = card(
    "Test Gray Blaster",
    &[FREE.types(Types::ARTIFACT).abilities(BLAST)],
);
static SHIELD: CardDef = card(
    "Test Shield",
    &[FREE
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&prevent_next_time_to_yours(
            Filter::All(&[creature(), yours()]),
            Colors::BLACK,
        ))])],
);
static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &BLACK, &GRAY, &SHIELD]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (4, BEAR.name),
    (2, BLACK.name),
    (2, GRAY.name),
    (3, SHIELD.name),
];

/// The first player's shield against `source` begins.
fn shield(g: &mut Game, source: Slot) {
    let spell = g.give(g.me, SHIELD.name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    g.pick_object(source);
}

fn blast(g: &mut Game, source: Slot, ability: u8, at: Option<Opt>) {
    g.pick(Opt::Activate {
        slot: source,
        ability: ObjectAbility::own(ability),
    });
    if let Some(at) = at {
        g.pick(at);
    }
    while !g.s.stack().is_empty() || g.is_paused() {
        g.current();
        g.choose(Choice(0));
    }
}

fn life(g: &Game, player: Seat) -> i64 {
    i64::from(g.s.player(player).life())
}

fn damage(g: &Game, slot: Slot) -> u64 {
    g.s.object(slot).damage().into()
}

/// You and your two creatures, one of which arrived after the shield began, would each be dealt 2: 6
/// life from a black source and none from another. Your artifact is dealt its damage. The next blast
/// is dealt in full.
#[test]
fn one_shield_covers_you_and_your_creatures_once() {
    for (blaster, gained) in [(&BLACK, 6), (&GRAY, 0)] {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let (me, them) = (g.me, g.them);
        let source = g.give(me, blaster.name, Zone::Battlefield);
        let mine = g.give(me, BEAR.name, Zone::Battlefield);
        let theirs = g.give(them, BEAR.name, Zone::Battlefield);
        shield(&mut g, source);
        let late = g.give(me, BEAR.name, Zone::Battlefield);
        blast(&mut g, source, 0, None);
        assert_eq!((life(&g, me), life(&g, them)), (20 + gained, 18));
        assert_eq!((damage(&g, mine), damage(&g, late)), (0, 0));
        assert_eq!(damage(&g, theirs), 2);
        blast(&mut g, source, 0, None);
        assert_eq!(life(&g, me), 18 + gained);
        assert_eq!((damage(&g, mine), damage(&g, late)), (2, 2));
    }
}

/// Damage to another player's creature, damage that can't be prevented and damage from another source
/// leave the shield as it is.
#[test]
fn other_damage_does_not_use_it_up() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let source = g.give(me, BLACK.name, Zone::Battlefield);
    let other = g.give(me, GRAY.name, Zone::Battlefield);
    let theirs = g.give(them, BEAR.name, Zone::Battlefield);
    shield(&mut g, source);
    blast(&mut g, source, 1, Some(Opt::Object(theirs)));
    blast(&mut g, source, 1, Some(Opt::Player(me)));
    assert_eq!((damage(&g, theirs), life(&g, me)), (1, 19));
    blast(&mut g, other, 0, None);
    assert_eq!(life(&g, me), 17);
    blast(&mut g, source, 0, None);
    assert_eq!(life(&g, me), 19, "2 prevented and gained");
}

/// Two shields against one source: the second waits for the next time.
#[test]
fn a_second_shield_waits() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let source = g.give(me, BLACK.name, Zone::Battlefield);
    let mine = g.give(me, BEAR.name, Zone::Battlefield);
    shield(&mut g, source);
    shield(&mut g, source);
    for gained in [4, 8, 6] {
        blast(&mut g, source, 0, None);
        assert_eq!(life(&g, me), 20 + gained);
    }
    assert_eq!(damage(&g, mine), 2);
}
