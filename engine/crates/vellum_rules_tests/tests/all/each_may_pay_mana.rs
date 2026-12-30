//! "Each player sacrifices a permanent of their choice unless they pay {1}" ([`each_may_pay`] of
//! mana, see CR 118.12a): everyone has paid or declined before anything is sacrificed, and then
//! those who did not pay sacrifice at once ([CR 101.4]).
//!
//! [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile, Slot};

static TOLL: CardDef = card(
    "Test Toll",
    &[Face::EMPTY
        .types(Types::SORCERY)
        .cost(ManaCost::NONE)
        .abilities(&[Ability::spell().effect(&each_may_pay(
            Players::EachPlayer,
            Cost::mana(mana("{1}")),
            &sacrifice_chosen(Players::Unpaid, Filter::Any, 1),
        ))])],
);
/// "Whenever another creature dies, you gain 1 life", which sees what dies with it.
static MOURNER: CardDef = card(
    "Test Mourner",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
        ))
        .effect(&gain_life(you(), 1))])],
);
static ROCK: CardDef = card(
    "Test Rock",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &TOLL, &MOURNER, &ROCK]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, TOLL.name),
    (4, MOURNER.name),
    (4, ROCK.name),
];

/// The Toll resolving, with a Mourner of each player's and a Rock of each player in `payers`.
fn toll(rocks: [bool; 2]) -> (Game, [Slot; 2], Vec<Slot>) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let players = [g.me, g.them];
    let mourners = players.map(|player| g.give(player, MOURNER.name, Zone::Battlefield));
    let mut given = Vec::new();
    for (player, rock) in players.into_iter().zip(rocks) {
        if rock {
            given.push(g.give(player, ROCK.name, Zone::Battlefield));
        }
    }
    let spell = g.give(g.me, TOLL.name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    (g, mourners, given)
}

/// Each Mourner sees the other die, so both abilities trigger.
#[test]
fn those_who_cannot_pay_are_not_asked_and_sacrifice_together() {
    let (mut g, mourners, _) = toll([false, false]);
    for _ in 0..6 {
        if g.current().kind == DecisionKind::Priority && !g.s.stack().is_empty() {
            g.pass_both();
        }
    }
    assert!(
        mourners
            .iter()
            .all(|&slot| g.s.object(slot).zone() == Zone::Graveyard)
    );
    assert_eq!(g.s.player(g.me).life(), 21);
    assert_eq!(g.s.player(g.them).life(), 21);
}

#[test]
fn nothing_is_sacrificed_until_the_last_player_has_answered() {
    let (mut g, mourners, _) = toll([true, true]);
    let d = g.current();
    assert_eq!((d.kind, d.player), (DecisionKind::YesNo, g.me));
    g.pick(Opt::No);
    let d = g.current();
    assert_eq!((d.kind, d.player), (DecisionKind::YesNo, g.them));
    assert_eq!(g.s.object(mourners[0]).zone(), Zone::Battlefield);
    g.pick(Opt::Yes);
    // The player who declined chooses between their Mourner and their Rock.
    assert_eq!(g.current().player, g.me);
    g.pick_object(mourners[0]);
    g.current();
    assert_eq!(g.s.object(mourners[0]).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(mourners[1]).zone(), Zone::Battlefield);
}

#[test]
fn nobody_sacrifices_when_everyone_pays() {
    let (mut g, mourners, rocks) = toll([true, true]);
    g.pick(Opt::Yes);
    g.pick(Opt::Yes);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    for slot in mourners.into_iter().chain(rocks) {
        assert_eq!(g.s.object(slot).zone(), Zone::Battlefield);
    }
}
