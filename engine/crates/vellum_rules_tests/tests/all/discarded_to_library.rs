//! "If a spell or ability an opponent controls causes you to discard a card, you may reveal that
//! card and put it on top of your library instead of putting it anywhere else" (see CR 614.1a):
//! what the opponent learns. The card is hidden while its owner is asked, is revealed only on a
//! yes, and several put on top together are arranged unseen (see CR 401.4).

use vellum_card::effect::build::{discard, may_pay_cost, target_player};
use vellum_card::prelude::mana;
use vellum_card::{Cost, CostPart, Filter, Purpose, Replacement};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::bitboard::Bitboard;
use crate::facade::card::{Ability, CardDef, Face, TargetSpec, Types};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Event;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile, Scratch};

/// A land with the replacement.
static KEEPER: CardDef = vellum_card::definition::card(
    "Test Keeper",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::replacing(&Replacement::DISCARDED_TO_LIBRARY_TOP)])],
);
/// A free sorcery: "Target opponent discards three cards."
static STRIP: CardDef = vellum_card::definition::card(
    "Test Strip",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&discard(target_player(), 3))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// A free sorcery: "Target opponent may pay {1} and discard a card."
static BARGAIN: CardDef = vellum_card::definition::card(
    "Test Bargain",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell()
            .target(&TargetSpec::opponent())
            .effect(&may_pay_cost(
                target_player(),
                Cost::of(mana("{1}"), &[CostPart::discard(Filter::Any)]),
            ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static FIRST: CardDef = plain("Test First");
static SECOND: CardDef = plain("Test Second");
static THIRD: CardDef = plain("Test Third");

const fn plain(name: &'static str) -> CardDef {
    vellum_card::definition::card(name, &[const { Face::EMPTY.types(Types::ARTIFACT) }])
}

static CARDS: CardTable =
    CardTable::new(&[&LAND, &KEEPER, &STRIP, &BARGAIN, &FIRST, &SECOND, &THIRD]);

const DECK: &Decklist = &[
    (40, LAND.name),
    (4, KEEPER.name),
    (4, STRIP.name),
    (4, BARGAIN.name),
    (4, FIRST.name),
    (4, SECOND.name),
    (4, THIRD.name),
];

/// A game in which `spell`, which targets the opponent, who has the replacement and holds these
/// cards, is resolving.
fn discarding<const N: usize>(spell: &str, cards: [&str; N]) -> (Game, [Slot; N]) {
    let (mut g, hand) = casting(spell, cards);
    g.pass_both();
    (g, hand)
}

/// The same with `spell` still on the stack.
fn casting<const N: usize>(spell: &str, cards: [&str; N]) -> (Game, [Slot; N]) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.x = Scratch::recording();
    let (me, them) = (g.me, g.them);
    g.give(them, KEEPER.name, Zone::Battlefield);
    g.give(them, LAND.name, Zone::Battlefield);
    let hand = cards.map(|name| g.give(them, name, Zone::Hand));
    let spell = g.give(me, spell, Zone::Hand);
    g.main(me);
    g.pick(cast(spell));
    while g.current().kind != DecisionKind::Priority {
        g.pick(Opt::Player(them));
    }
    (g, hand)
}

/// The opponent picks each of `cards` to discard, the last of which is not asked about where it is
/// the only card left.
fn pick_discards(g: &mut Game, cards: &[Slot]) {
    for &slot in cards {
        if g.current().prompt.purpose == Purpose::Discard {
            g.pick_object(slot);
        }
    }
}

fn revealed(g: &mut Game) -> Vec<Slot> {
    (g.x.events.drain())
        .filter_map(|event| match event {
            Event::Reveal { slot, .. } => Some(slot),
            _ => None,
        })
        .collect()
}

#[test]
fn a_card_is_revealed_only_once_its_owner_puts_it_on_top() {
    let (mut g, hand) = discarding(STRIP.name, [FIRST.name, SECOND.name, THIRD.name]);
    pick_discards(&mut g, &hand);
    let mut asked = Vec::new();
    for answer in [Opt::No, Opt::Yes, Opt::No] {
        let question = g.current();
        assert_eq!(question.player, g.them);
        assert_eq!(
            (question.kind, question.prompt.purpose),
            (DecisionKind::YesNo, Purpose::Move)
        );
        assert!(
            hand.iter().all(|&slot| !g.s.knows(g.me, slot)),
            "nothing is shown before the last answer"
        );
        asked.push(question.about.sole().expect("the card asked about"));
        g.pick(answer);
    }
    assert_eq!(revealed(&mut g), [asked[1]]);
    assert_eq!(g.s.object(asked[1]).zone(), Zone::Library);
    assert!(g.s.knows(g.me, asked[1]), "it was revealed on its way");
    for slot in [asked[0], asked[2]] {
        assert_eq!(g.s.object(slot).zone(), Zone::Graveyard);
    }
}

#[test]
fn what_an_opponent_knew_of_the_hand_they_still_know() {
    let (mut g, [first, second]) = casting(BARGAIN.name, [FIRST.name, SECOND.name]);
    let me = g.me;
    g.s.look(&mut g.x.events, me, Bitboard::single(second));
    g.pass_both();
    g.pick(Opt::Yes);
    pick_discards(&mut g, &[first]);
    g.pick(Opt::Yes);
    assert_eq!(g.s.object(first).zone(), Zone::Library);
    assert!(g.s.knows(me, first) && g.s.knows(me, second));
}

#[test]
fn cards_put_on_top_together_keep_their_order_secret() {
    let (mut g, hand) = discarding(STRIP.name, [FIRST.name, SECOND.name, THIRD.name]);
    pick_discards(&mut g, &hand);
    for _ in hand {
        g.pick(Opt::Yes);
    }
    // The lowest is picked first: the third, then the first.
    for slot in [hand[2], hand[0]] {
        assert_eq!(g.current().prompt.purpose, Purpose::PileOrder);
        assert_eq!(g.current().player, g.them);
        g.pick_object(slot);
    }
    assert_eq!(revealed(&mut g).len(), 3);
    let top: Vec<_> = (g.s.library_cards_from_top(g.them).take(3)).collect();
    assert_eq!(
        (top.iter().map(|&slot| g.s.definition_name(&g.t, slot))).collect::<Vec<_>>(),
        [SECOND.name, FIRST.name, THIRD.name]
    );
    for slot in top {
        assert!(g.s.knows(g.them, slot));
        assert!(!g.s.knows(g.me, slot), "the owner doesn't reveal the order");
    }
}

#[test]
fn a_payment_an_opponents_spell_offers_is_a_discard_they_cause() {
    let (mut g, [card]) = discarding(BARGAIN.name, [FIRST.name]);
    assert_eq!(g.current().prompt.purpose, Purpose::MayPay);
    g.pick(Opt::Yes);
    pick_discards(&mut g, &[card]);
    assert_eq!(g.current().prompt.purpose, Purpose::Move);
    g.pick(Opt::Yes);
    assert_eq!(g.s.object(card).zone(), Zone::Library);
}
