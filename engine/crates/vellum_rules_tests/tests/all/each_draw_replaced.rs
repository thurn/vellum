//! "Until end of turn, if target player would draw a card, instead that player skips that draw and
//! you draw a card." (`replace_draws_until`, see CR 614.11): it replaces each draw of the turn and
//! not only the next, never applies twice to one draw (see CR 614.5), and works on an empty library.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Seat;
use crate::facade::replacement::event::Sink;
use crate::facade::state::{TurnStep, Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, GameTable, Large, Opt, Profile, Replay, Scratch,
    State, Step, apply, next,
};
use vellum_kernel::format::Format;

static HIJACK: CardDef = card(
    "Test Hijack",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().target(&TargetSpec::player()).effect(
            &replace_draws_until(target_player(), &draw(you(), 1), Duration::EndOfTurn),
        )])],
);

/// "Draw three cards."
static DRAW_THREE: CardDef = card(
    "Test Hijacked Draw Three",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&draw(you(), 3))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &HIJACK, &DRAW_THREE]);

const DECK: &Decklist = &[(30, LAND.name), (3, HIJACK.name), (4, DRAW_THREE.name)];

/// `player` casts `name`, at `target` if it has one, and it resolves.
fn casts(g: &mut Game, player: Seat, name: &str, target: Option<Seat>) {
    let spell = g.give(player, name, Zone::Hand);
    g.s.board().set_priority(player);
    g.pick(cast(spell));
    if let Some(target) = target {
        g.pick(Opt::Player(target));
    }
    g.pass_both();
    assert!(g.s.stack().is_empty());
}

/// How many cards I and they draw as `player` is told to draw three.
fn drawn(g: &mut Game, player: Seat) -> [usize; 2] {
    let (me, them) = (g.me, g.them);
    let hands =
        |g: &Game| [me, them].map(|p| g.s.zone(ZoneKey::Of(p, Zone::Hand)).count() as usize);
    let before = hands(g);
    casts(g, player, DRAW_THREE.name, None);
    let after = hands(g);
    [after[0] - before[0], after[1] - before[1]]
}

#[test]
fn each_draw_of_the_turn_is_replaced() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    casts(&mut g, me, HIJACK.name, Some(them));
    assert_eq!(drawn(&mut g, them), [3, 0]);
    assert_eq!(drawn(&mut g, them), [3, 0]);
    assert_eq!(drawn(&mut g, me), [3, 0], "my own draws are mine");
    g.s.check_invariants(&g.t).expect("kernel invariants hold");
}

/// See CR 614.5: the draw it makes is not replaced again, but the next one is.
#[test]
fn a_player_who_hijacks_their_own_draws_draws_as_usual() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    casts(&mut g, me, HIJACK.name, Some(me));
    casts(&mut g, me, HIJACK.name, Some(me));
    assert_eq!(drawn(&mut g, me), [3, 0]);
}

#[test]
fn two_players_who_hijack_each_other_draw_as_usual() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    casts(&mut g, me, HIJACK.name, Some(them));
    casts(&mut g, them, HIJACK.name, Some(me));
    assert_eq!(drawn(&mut g, them), [0, 3]);
    assert_eq!(drawn(&mut g, me), [3, 0]);
}

/// See CR 614.11: "These effects are applied even if no cards could be drawn".
#[test]
fn a_draw_from_an_empty_library_is_replaced() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    casts(&mut g, me, HIJACK.name, Some(them));
    let spell = g.give(them, DRAW_THREE.name, Zone::Hand);
    while let Some(&slot) = g.s.library(them).iter().next() {
        g.s.move_object(&mut Sink::off(), slot, Zone::Exile, Place::Top)
            .unwrap();
    }
    let before = g.s.library(me).len();
    g.s.board().set_priority(them);
    g.pick(cast(spell));
    g.pass_both();
    assert_eq!(g.s.library(me).len(), before - 3);
    assert_eq!(g.s.outcome(), None);
}

/// See CR 616.1: "the affected player chooses one to apply". Each effect is shown as the card of the
/// player who made it.
#[test]
fn a_player_whom_two_others_hijack_chooses_who_draws() {
    let decks = vec![DECK; 3];
    let sideboards: Vec<&Decklist> = vec![&[]; 3];
    let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards).unwrap();
    let mut s = State::<Large>::deal(&t, 5, Profile::EXACT).unwrap();
    let [first, second, third] = [Seat::P0, Seat::P1, Seat::P2];
    s.board().begin_at(1, third, TurnStep::PrecombatMain);
    let mut x = Scratch::new();
    for (player, name) in [
        // A spell in hand, so that the engine stops each time the third player has priority.
        (third, HIJACK.name),
        (first, HIJACK.name),
        (second, HIJACK.name),
        (third, DRAW_THREE.name),
    ] {
        let spell = (crate::fixture_slots(s.zone(ZoneKey::Of(player, Zone::Library))))
            .find(|&slot| s.definition_name(&t, slot) == name)
            .expect("a card of that name");
        s.board().place(spell, Zone::Hand).unwrap();
        if (player, name) == (third, HIJACK.name) {
            continue;
        }
        s.board().set_priority(player);
        crate::facade::rederive(&mut s, &t).unwrap();
        let libraries = |s: &State<Large>| [first, second].map(|p| s.library(p).len());
        let before = libraries(&s);
        let mut asked = 0;
        let mut picks = vec![Opt::Cast {
            slot: spell,
            face: vellum_card::FaceIx::FRONT,
            costs: Castings::NONE,
        }];
        loop {
            let d = match next(&mut s, &t, &mut x, &mut Replay) {
                Step::Decide(d) => d,
                Step::Over(o) => panic!("the game ended: {o:?}"),
            };
            let opt = match d.kind {
                DecisionKind::Priority if picks.is_empty() && s.stack().is_empty() => break,
                DecisionKind::Priority => picks.pop().unwrap_or(Opt::Pass),
                DecisionKind::Target => Opt::Player(third),
                DecisionKind::ChooseObject => {
                    assert_eq!((d.player, d.len()), (third, 2));
                    asked += 1;
                    // The second player's, whose card is theirs.
                    let theirs = (0..d.len())
                        .filter_map(|i| d.candidates.option(Choice::at(i)))
                        .find(|&opt| {
                            matches!(opt, Opt::Object(slot)
                                if s.object(slot).owner() == Some(second))
                        });
                    theirs.expect("a card of the second player's")
                }
                kind => panic!("{kind:?}"),
            };
            let at = (0..d.len())
                .map(Choice::at)
                .find(|&c| d.candidates.option(c) == Some(opt))
                .unwrap_or_else(|| panic!("{opt:?} not offered in {d:?}"));
            apply(&mut s, &t, &mut x, &mut Replay, at);
        }
        if player == third {
            assert_eq!(asked, 3, "each draw is a choice");
            assert_eq!(libraries(&s), [before[0], before[1] - 3]);
        }
    }
}
