//! "Each player chooses up to two cards in their hand, then shuffles the rest into their library"
//! ([`PlayersEffect::KeepInHandShuffleRest`]): everyone chooses before anyone shuffles.
//!
//! [`PlayersEffect::KeepInHandShuffleRest`]: vellum_card::PlayersEffect::KeepInHandShuffleRest

use vellum_card::prelude::{
    Ability, CardDef, Effect, Face, Filter, ManaCost, Types, card, create_tokens, each_player,
    keep_in_hand_shuffle_rest, permanents, return_to_hand, sequence, you,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Event;
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile, Scratch};

static KEEP: CardDef = card(
    "Test Keep Two",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[
            Ability::spell().effect(&Effect::Keyword(&keep_in_hand_shuffle_rest(
                each_player(),
                2,
            ))),
        ])],
);
/// Free sorcery: "Create two tokens. Return all permanents to their owners' hands. Each player
/// chooses up to two cards in their hand, then shuffles the rest into their library."
static BOUNCE: CardDef = card(
    "Test Bounce Tokens",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&sequence(&[
            create_tokens(you(), &TOKEN, 2),
            return_to_hand(permanents(Filter::Any)),
            Effect::Keyword(&keep_in_hand_shuffle_rest(each_player(), 2)),
        ]))])],
)
.creating(&[&TOKEN]);
static TOKEN: CardDef = plain("Test Token");
static FIRST: CardDef = plain("Test First");
static SECOND: CardDef = plain("Test Second");
static THIRD: CardDef = plain("Test Third");

const fn plain(name: &'static str) -> CardDef {
    card(name, &[const { Face::EMPTY.types(Types::ARTIFACT) }])
}

static CARDS: CardTable = CardTable::new(&[&LAND, &KEEP, &BOUNCE, &FIRST, &SECOND, &THIRD]);
const DECK: &Decklist = &[
    (40, LAND.name),
    (4, KEEP.name),
    (4, BOUNCE.name),
    (4, FIRST.name),
    (4, SECOND.name),
    (4, THIRD.name),
];

/// A game in which the spell is resolving, with these cards in each player's hand.
fn keeping<const M: usize, const N: usize>(
    mine: [&str; M],
    theirs: [&str; N],
) -> (Game, [Slot; M], [Slot; N]) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.x = Scratch::recording();
    let (me, them) = (g.me, g.them);
    let mine = mine.map(|name| g.give(me, name, Zone::Hand));
    let theirs = theirs.map(|name| g.give(them, name, Zone::Hand));
    let spell = g.give(me, KEEP.name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    (g, mine, theirs)
}

fn hand(g: &Game, player: Seat) -> Vec<Slot> {
    crate::fixture_slots(g.s.zone(ZoneKey::Of(player, Zone::Hand))).collect()
}

fn shuffled(g: &mut Game) -> Vec<Seat> {
    (g.x.events.drain())
        .filter_map(|event| match event {
            Event::LibraryShuffled { player } => Some(player),
            _ => None,
        })
        .collect()
}

#[test]
fn everyone_chooses_before_the_rest_of_any_hand_is_shuffled_away() {
    let (mut g, mine, theirs) = keeping(
        [FIRST.name, SECOND.name, THIRD.name],
        [FIRST.name, SECOND.name, THIRD.name],
    );
    let (me, them) = (g.me, g.them);
    assert_eq!(g.current().player, me);
    g.pick(Opt::Object(mine[1]));
    g.pick(Opt::Done);
    // The other player chooses while every card is still in hand, and learns nothing of it.
    assert_eq!(g.current().player, them);
    assert_eq!(hand(&g, me).len(), 3);
    assert!(mine.iter().all(|&slot| !g.s.knows(them, slot)));
    g.pick(Opt::Object(theirs[0]));
    g.pick(Opt::Object(theirs[2]));
    // Two is the most, so nobody is asked again.
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(hand(&g, me), [mine[1]]);
    let mut kept = [theirs[0], theirs[2]];
    kept.sort_unstable();
    assert_eq!(hand(&g, them), kept);
    assert_eq!(shuffled(&mut g), [me, them]);
}

/// A player may shuffle away cards they could keep, and one who keeps everything still shuffles.
#[test]
fn a_player_may_keep_none_or_all_and_shuffles_either_way() {
    let (mut g, _, theirs) = keeping([FIRST.name, SECOND.name], [THIRD.name]);
    let (me, them) = (g.me, g.them);
    g.pick(Opt::Done);
    g.pick(Opt::Object(theirs[0]));
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert!(hand(&g, me).is_empty());
    assert_eq!(hand(&g, them), theirs);
    assert_eq!(shuffled(&mut g), [me, them]);
}

#[test]
fn an_empty_hand_is_not_asked_about() {
    let (mut g, [], []) = keeping([], []);
    let (me, them) = (g.me, g.them);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(shuffled(&mut g), [me, them]);
}

/// A token returned to a hand is still there as the players choose, and it is no card to keep.
#[test]
fn tokens_returned_to_a_hand_are_not_offered() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let card = g.give(me, FIRST.name, Zone::Hand);
    let spell = g.give(me, BOUNCE.name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    let question = g.current();
    assert_eq!(question.len(), 2, "the card, or no more: {question:?}");
    g.pick(Opt::Object(card));
    assert_eq!(g.decide().kind, DecisionKind::Priority);
    assert_eq!(hand(&g, me), [card]);
}
