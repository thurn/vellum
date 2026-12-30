//! "[This spell] deals 3 damage to target creature. Other creatures can't attack this turn."
//! ([`Governed::Attack`] of a group that leaves the target out, [`Governed::spared_target`]), with
//! test-only cards. It is a rule of the turn, so it holds for a creature that arrives after it (see
//! CR 611.2c), and it is asked as attackers are declared (see CR 508.1c). "Creatures that player
//! controls can't attack this turn" is the same ban on the creatures of a player a spell targets.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::combat::attack_refusal;
use crate::facade::decision::Refusal;
use crate::facade::ids::{Seat, Slot};
use crate::facade::reference::verify_all_paths;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Duration as Lasting;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, Opt, Profile, observe};

const OTHERS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::OneOf(&target())),
]));

static BOLT: CardDef = card(
    "Test Bolt",
    &[Face::EMPTY
        .types(Types::INSTANT)
        .cost(ManaCost::generic(0))
        .abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(3),
                },
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Attack(OTHERS),
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
            ]))])],
);

static HOBBLE: CardDef = card(
    "Test Hobble",
    &[Face::EMPTY
        .types(Types::INSTANT)
        .cost(ManaCost::generic(0))
        .abilities(&[Ability::spell()
            .target(&TargetSpec::player())
            .effect(&change_rule(
                &RuleChange {
                    players: target_player(),
                    what: Governed::Attack(permanents(Filter::Types(Types::CREATURE))),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ))])],
);

const fn body(size: i8) -> Face {
    Face {
        types: Types::CREATURE,
        power: Some(size),
        toughness: Some(size),
        ..Face::EMPTY
    }
}
static BEAR: CardDef = card("Test Bear", &[body(2)]);
static BEAST: CardDef = card("Test Beast", &[body(4)]);

static CARDS: CardTable = CardTable::new(&[&LAND, &BOLT, &HOBBLE, &BEAR, &BEAST]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (3, BOLT.name),
    (4, BEAR.name),
    (4, BEAST.name),
];

/// [`DECK`] with the spell that targets a player.
const HOBBLING: &Decklist = &[(20, LAND.name), (2, HOBBLE.name), (4, BEAR.name)];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Has `player`, who has priority, cast the spell at `target`.
fn aim(g: &mut Game, player: Seat, target: Slot) {
    let bolt = g.give(player, BOLT.name, Zone::Hand);
    g.pick(cast(bolt));
    if !g.s.stack().iter().any(|entry| !entry.targets.is_empty()) {
        g.pick_object(target);
    }
}

fn can_attack(g: &mut Game, slot: Slot) -> bool {
    g.current();
    let active = g.s.turn().active();
    let refusal = attack_refusal(observe(&g.s, &g.t, &mut g.x, active), &g.t, slot);
    assert!(matches!(
        refusal,
        None | Some(Refusal::CantAttack { by: None })
    ));
    refusal.is_none()
}

#[test]
fn the_target_attacks_and_no_other_creature_does_until_the_turn_ends() {
    let mut g = game();
    let me = g.me;
    let beast = g.give(me, BEAST.name, Zone::Battlefield);
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    aim(&mut g, me, beast);
    g.pass_both();
    assert_eq!(g.s.object(beast).zone(), Zone::Battlefield);
    let late = g.give(me, BEAR.name, Zone::Battlefield);
    assert!(can_attack(&mut g, beast));
    assert!(!can_attack(&mut g, bear));
    assert!(
        !can_attack(&mut g, late),
        "it arrived after the effect began"
    );
    // Attackers are declared under it.
    g.at(me, TurnStep::BeginningOfCombat);
    let d = g.decide();
    assert_eq!(g.s.turn().step(), TurnStep::DeclareAttackers);
    verify_all_paths(&g.s, &g.t);
    let attacks = |slot| index_of(&d, Opt::Attack { slot, band: None }).is_some();
    assert!(attacks(beast) && !attacks(bear) && !attacks(late));
    g.s.expire(Lasting::EndOfTurn);
    assert!(can_attack(&mut g, bear));
}

#[test]
fn creatures_the_targeted_player_controls_cant_attack_and_others_can() {
    for at_me in [true, false] {
        let mut g = Game::with(&CARDS, HOBBLING, Profile::EXACT);
        let (me, them) = (g.me, g.them);
        let bear = g.give(me, BEAR.name, Zone::Battlefield);
        let hobble = g.give(me, HOBBLE.name, Zone::Hand);
        g.pick(cast(hobble));
        g.pick(Opt::Player(if at_me { me } else { them }));
        g.pass_both();
        let late = g.give(me, BEAR.name, Zone::Battlefield);
        assert_eq!(can_attack(&mut g, bear), !at_me);
        assert_eq!(can_attack(&mut g, late), !at_me);
        g.s.expire(Lasting::EndOfTurn);
        assert!(can_attack(&mut g, bear));
    }
}

#[test]
fn a_target_that_has_died_leaves_no_creature_to_attack() {
    let mut g = game();
    let me = g.me;
    let dies = g.give(me, BEAR.name, Zone::Battlefield);
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    aim(&mut g, me, dies);
    g.pass_both();
    // A spell to cast keeps the turn from passing by with nothing to decide.
    g.give(me, BOLT.name, Zone::Hand);
    g.decide();
    assert_eq!(g.s.object(dies).zone(), Zone::Graveyard);
    assert!(!can_attack(&mut g, bear));
    // Returned to the battlefield, it is a new object (see CR 400.7).
    g.s.move_object(&mut Sink::off(), dies, Zone::Battlefield, Place::Top)
        .unwrap();
    g.s.board().set_sick(dies, false);
    assert!(!can_attack(&mut g, dies));
}

#[test]
fn an_opponents_spell_stops_the_active_players_creatures() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let theirs = g.give(them, BEAST.name, Zone::Battlefield);
    let mine = g.give(me, BEAST.name, Zone::Battlefield);
    g.s.board().set_priority(them);
    aim(&mut g, them, theirs);
    g.pass_both();
    assert!(!can_attack(&mut g, mine));
}

#[test]
fn two_with_different_targets_stop_every_creature() {
    let mut g = game();
    let me = g.me;
    let [one, other] = [BEAST.name; 2].map(|name| g.give(me, name, Zone::Battlefield));
    aim(&mut g, me, one);
    g.pass_both();
    assert!(can_attack(&mut g, one));
    aim(&mut g, me, other);
    g.pass_both();
    assert!(!can_attack(&mut g, one));
    assert!(!can_attack(&mut g, other));
}

#[test]
fn with_an_illegal_target_the_spell_does_nothing() {
    let mut g = game();
    let me = g.me;
    let gone = g.give(me, BEAST.name, Zone::Battlefield);
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    aim(&mut g, me, gone);
    g.s.move_object(&mut Sink::off(), gone, Zone::Hand, Place::Top)
        .unwrap();
    g.pass_both();
    assert!(g.s.stack().is_empty());
    assert!(can_attack(&mut g, bear));
}

#[test]
fn a_creature_that_already_attacks_stays_in_combat() {
    let mut g = game();
    let me = g.me;
    let beast = g.give(me, BEAST.name, Zone::Battlefield);
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    g.give(me, BOLT.name, Zone::Hand);
    g.at(me, TurnStep::BeginningOfCombat);
    let d = g.decide();
    if d.kind == crate::facade::DecisionKind::Priority {
        g.pass_both();
    }
    g.pick(Opt::Attack {
        slot: bear,
        band: None,
    });
    g.pick(Opt::Done);
    aim(&mut g, me, beast);
    g.pass_both();
    assert!(g.s.object(bear).is_attacking());
}
