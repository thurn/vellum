//! "This creature gains 'You may play lands from your graveyard' and 'You may play an additional
//! land on each of your turns.'": permissions about land plays that an effect gives a permanent as
//! abilities ([CR 109.5]): "The words “you” and “your” on an object refer to the object’s
//! controller". Each ability adds its own land play (see CR 305.2).
//!
//! [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095

use vellum_card::prelude::{
    Ability, CardDef, Cost, Duration, Face, Governed, Modification, Players, RuleChange, Types,
    When, Zone as CardZone, card, modify, this,
};
use vellum_card::{AbilityIx, ObjectAbility};

use super::LAND;
use super::cast::Game;
use crate::facade::castable_from_graveyard;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, Opt, Profile, land_plays_left};

/// "You may play an additional land on each of your turns."
static EXTRA: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::ExtraLandPlays(1),
    when: When::AsUsual,
};

/// "{0}: This creature gains 'You may play lands from your graveyard' and 'You may play an
/// additional land on each of your turns.'"
static SCOUT: CardDef = card(
    "Test Scout",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::activated(Cost::NONE).effect(&modify(
            this(),
            &[Modification::grant(0), Modification::grant(1)],
            Duration::Indefinite,
        ))])
        .grants(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::PlayLandsFrom(CardZone::Graveyard),
                when: When::AsUsual,
            }),
            Ability::rule_change(&EXTRA),
        ])],
);

/// "You may play an additional land on each of your turns." and "{0}: This creature gains 'You may
/// play an additional land on each of your turns.'"
static FORAGER: CardDef = card(
    "Test Forager",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[
            Ability::activated(Cost::NONE).effect(&modify(
                this(),
                &[Modification::grant(0)],
                Duration::Indefinite,
            )),
            Ability::rule_change(&EXTRA),
        ])
        .grants(&[Ability::rule_change(&EXTRA)])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &SCOUT, &FORAGER]);

const DECK: &Decklist = &[(34, LAND.name), (4, SCOUT.name), (2, FORAGER.name)];

fn activate(g: &mut Game, slot: Slot) {
    g.pick(Opt::Activate {
        slot,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    });
    g.pass_both();
}

/// How many lands `player` may still play this turn, once the layers are current.
fn left(g: &mut Game, player: Seat) -> u32 {
    g.current();
    land_plays_left(&g.s, &g.t, player)
}

#[test]
fn the_controller_plays_graveyard_lands_and_one_more_until_the_creature_leaves() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let scout = g.give(me, SCOUT.name, Zone::Battlefield);
    let land = g.give(me, LAND.name, Zone::Graveyard);
    let theirs = g.give(them, LAND.name, Zone::Graveyard);
    g.main(me);
    assert_eq!(left(&mut g, me), 1);
    assert!(castable_from_graveyard(&g.s, &g.t, me).is_empty());

    activate(&mut g, scout);
    assert_eq!((left(&mut g, me), left(&mut g, them)), (2, 1));
    assert!(castable_from_graveyard(&g.s, &g.t, me).contains(land));
    assert!(!castable_from_graveyard(&g.s, &g.t, them).contains(theirs));
    g.pick(Opt::PlayLand(land));
    assert_eq!(g.s.object(land).zone(), Zone::Battlefield);
    assert_eq!(left(&mut g, me), 1);

    g.s.move_object(&mut Sink::off(), scout, Zone::Graveyard, Place::Top)
        .unwrap();
    assert_eq!(left(&mut g, me), 0);
}

/// A creature given the ability twice has it twice, and each of two creatures has its own.
#[test]
fn each_ability_given_adds_a_land_play() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let scout = g.give(me, SCOUT.name, Zone::Battlefield);
    let other = g.give(me, SCOUT.name, Zone::Battlefield);
    g.main(me);
    activate(&mut g, scout);
    activate(&mut g, scout);
    assert_eq!(left(&mut g, me), 3);
    activate(&mut g, other);
    assert_eq!(left(&mut g, me), 4);
}

/// The permanent prints the very rule it is given, and has both abilities.
#[test]
fn a_printed_ability_and_the_same_one_given_each_add_a_land_play() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let forager = g.give(me, FORAGER.name, Zone::Battlefield);
    g.main(me);
    assert_eq!(left(&mut g, me), 2);
    activate(&mut g, forager);
    assert_eq!(left(&mut g, me), 3);
}
