//! "Enchanted creature can't be the target of abilities from artifact sources."
//! ([`Governed::CantBeTargetedByAbilities`]): those of every player, the creature's own controller
//! included, and no spell. An ability already aimed at the creature does nothing to it.

use vellum_card::{
    Ability, CardDef, Face, Filter, Governed, ManaCost, Objects, Players, RuleChange, Subtype,
    Subtypes, TargetSpec, Types, When,
};

use super::super::LAND;
use super::super::cast::Game;
use super::{
    BOMB, CHARM, CREATURE, ENGINE, KILL, activate, aim, card, cast_at, creature, offers_tap,
};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Profile};

static NO_ARTIFACTS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CantBeTargetedByAbilities {
        objects: Objects::AttachedTo,
        sources: &Filter::Types(Types::ARTIFACT),
    },
    when: When::Never,
};

static WARD: CardDef = card(
    "Test Source Ward",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::rule_change(&NO_ARTIFACTS),
        ]),
);
static PLAIN: CardDef = card("Test Source Plain", &CREATURE);

static CARDS: CardTable = CardTable::new(&[&LAND, &WARD, &PLAIN, &ENGINE, &CHARM, &BOMB, &KILL]);

fn game() -> Game {
    Game::with(
        &CARDS,
        &[
            (14, LAND.name),
            (2, WARD.name),
            (2, PLAIN.name),
            (1, ENGINE.name),
            (1, CHARM.name),
            (1, BOMB.name),
            (1, KILL.name),
        ],
        Profile::EXACT,
    )
}

/// My ward on `on`.
fn ward(g: &mut Game, on: Slot) {
    let me = g.me;
    let ward = g.give(me, WARD.name, Zone::Battlefield);
    g.s.board().attach(ward, on);
}

#[test]
fn no_players_artifact_can_aim_an_ability_at_it() {
    for (warded_is_mine, artifact_is_mine) in [(true, true), (false, true), (true, false)] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        let warded = creature(&mut g, if warded_is_mine { me } else { them }, &PLAIN);
        ward(&mut g, warded);
        let owner = if artifact_is_mine { me } else { them };
        let engine = g.give(owner, ENGINE.name, Zone::Battlefield);
        let charm = g.give(owner, CHARM.name, Zone::Battlefield);
        if !artifact_is_mine {
            super::pass(&mut g);
        }
        assert!(!offers_tap(&mut g, engine), "it is the only creature");
        activate(&mut g, charm);
        g.pass_both();
        assert!(g.s.object(warded).is_tapped());
    }
}

#[test]
fn the_ward_itself_and_other_creatures_are_not_shielded() {
    let mut g = game();
    let me = g.me;
    let warded = creature(&mut g, me, &PLAIN);
    let other = creature(&mut g, me, &PLAIN);
    ward(&mut g, warded);
    let engine = g.give(me, ENGINE.name, Zone::Battlefield);
    activate(&mut g, engine);
    aim(&mut g, other);
    g.pass_both();
    assert!(g.s.object(other).is_tapped());
    assert!(!g.s.object(warded).is_tapped());
}

#[test]
fn an_artifact_spell_can_target_it() {
    let mut g = game();
    let me = g.me;
    let warded = creature(&mut g, me, &PLAIN);
    ward(&mut g, warded);
    let kill = g.give(me, KILL.name, Zone::Hand);
    cast_at(&mut g, kill, warded);
    g.pass_both();
    assert_eq!(g.s.object(warded).zone(), Zone::Graveyard);
}

/// The artifact was sacrificed for the ability, and the creature was enchanted after it was
/// targeted.
#[test]
fn the_ability_of_an_artifact_that_has_left_does_nothing_to_it() {
    for warded_in_response in [true, false] {
        let mut g = game();
        let me = g.me;
        let target = creature(&mut g, me, &PLAIN);
        let bomb = g.give(me, BOMB.name, Zone::Battlefield);
        activate(&mut g, bomb);
        aim(&mut g, target);
        assert_eq!(g.s.object(bomb).zone(), Zone::Graveyard);
        if warded_in_response {
            ward(&mut g, target);
        }
        g.pass_both();
        assert!(g.s.stack().is_empty());
        assert_eq!(g.s.object(target).is_tapped(), !warded_in_response);
    }
}
