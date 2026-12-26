//! "Put N cards your opponents own from exile into their owners' graveyards" as an additional cost
//! ([`CostPart::process`]), with test-only cards: when it can be paid, that its cards are different
//! ones, and that a card exiled face down stands for the pile it is in (CR 406.4).

use vellum_card::ObjectAbility;
use vellum_card::effect::build::{
    exile, gain_life, permit_cast, sequence, those, top_of_library, you,
};
use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast, object_index};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile};

const SPELL: Face = Face {
    types: Types::SORCERY,
    abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
    has_mana_cost: true,
    ..Face::EMPTY
};

/// "As an additional cost to cast this spell, put a card an opponent owns from exile into that
/// player's graveyard. You gain 1 life."
static ONE: CardDef = card(
    "Test One",
    &[Face {
        additional_cost: &[CostPart::process(1)],
        ..SPELL
    }],
);

/// "As an additional cost to cast this spell, put two cards your opponents own from exile into
/// their owners' graveyards. You gain 1 life."
static TWO: CardDef = card(
    "Test Two",
    &[Face {
        additional_cost: &[CostPart::process(2)],
        ..SPELL
    }],
);

/// "{0}: Exile the top two cards of your library face down."
static VAULT: CardDef = card(
    "Test Vault",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::NONE).effect(&Effect::Keyword(
            &KeywordEffect::ExileFaceDown(top_of_library(&you(), 2)),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "{0}: Exile the top card of each opponent's library. You may cast that card this turn."
static THIEF: CardDef = card(
    "Test Thief",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::NONE).effect(&sequence(&[
            exile(top_of_library(&Players::EachOpponent, 1)),
            permit_cast(you(), those(), Duration::EndOfTurn, CastTerms::PLAIN),
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "If a card would be put into a graveyard from anywhere, exile it instead."
static WARD: CardDef = card(
    "Test Ward",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::replacing(&Replacement::put_into(
            &Filter::Any,
            vellum_card::Zone::Graveyard,
            vellum_card::Zone::Exile,
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&ONE, &TWO, &VAULT, &THIEF, &WARD, &LAND]);
const DECK: &Decklist = &[
    (15, "Test One"),
    (4, "Test Two"),
    (4, "Test Vault"),
    (4, "Test Thief"),
    (4, "Test Ward"),
    (29, "Test Land"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Their Vault exiles the top two cards of their library face down, which it returns, and then it
/// is `g.me`'s main phase.
fn face_down_pile(g: &mut Game, vault: Slot) -> [Slot; 2] {
    let (me, them) = (g.me, g.them);
    let top = g.s.library(them);
    let pile = [top[top.len() - 1], top[top.len() - 2]];
    g.main(them);
    g.pick(Opt::Activate {
        slot: vault,
        ability: ObjectAbility::own(0),
    });
    g.pass_both();
    for card in pile {
        assert_eq!(g.s.object(card).zone(), Zone::Exile);
        assert!(g.s.object(card).face().is_face_down());
        assert!(!g.s.knows(me, card));
    }
    g.main(me);
    pile
}

#[test]
fn the_cost_needs_a_card_an_opponent_owns_in_exile() {
    let mut g = game();
    let one = g.give(g.me, ONE.name, Zone::Hand);
    assert!(!g.offers_cast(one));
    g.give(g.me, LAND.name, Zone::Exile);
    g.give(g.them, LAND.name, Zone::Graveyard);
    assert!(!g.offers_cast(one), "none of these pays");
    let theirs = g.give(g.them, LAND.name, Zone::Exile);
    assert!(g.offers_cast(one));
    // The one card that can pay is taken without a question.
    g.pick(cast(one));
    assert_eq!(g.s.object(theirs).zone(), Zone::Graveyard);
    assert_eq!(g.s.stack().len(), 1);
}

#[test]
fn a_cost_of_two_takes_two_different_cards_together() {
    let mut g = game();
    let two = g.give(g.me, TWO.name, Zone::Hand);
    let first = g.give(g.them, LAND.name, Zone::Exile);
    assert!(!g.offers_cast(two), "one card can't pay twice");
    let second = g.give(g.them, ONE.name, Zone::Exile);
    let third = g.give(g.them, VAULT.name, Zone::Exile);
    g.pick(cast(two));
    assert_eq!(g.current().prompt.purpose, Purpose::Process);
    assert_eq!(g.current().prompt.most, 2);
    g.pick_object(first);
    assert_eq!(g.s.object(first).zone(), Zone::Exile, "both move together");
    assert_eq!(g.current().prompt.most, 1);
    g.pick_object(third);
    let zones = [first, second, third].map(|card| g.s.object(card).zone());
    assert_eq!(zones, [Zone::Graveyard, Zone::Exile, Zone::Graveyard]);
}

/// The cards of `pile` that the open question offers.
fn offered_of(g: &mut Game, pile: [Slot; 2]) -> Vec<Slot> {
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::Process);
    (pile.into_iter())
        .filter(|&card| object_index(&d, card).is_some())
        .collect()
}

/// Picking a face-down card takes one of the cards exiled with it at random, whichever was picked,
/// and never one exiled at another time.
#[test]
fn a_face_down_card_is_taken_at_random_from_its_own_pile() {
    let mut g = game();
    let vault = g.give(g.them, VAULT.name, Zone::Battlefield);
    let mut picked_itself = Vec::new();
    for seed in 0..8 {
        g.s.reseed(seed);
        let earlier = face_down_pile(&mut g, vault);
        let pile = face_down_pile(&mut g, vault);
        assert_eq!(g.s.exiled_face_down_with(pile[0]).count(), 2);
        let one = g.give(g.me, ONE.name, Zone::Hand);
        g.pick(cast(one));
        // One card stands for each pile, and any other card exiled face down stays with its own.
        let standing = offered_of(&mut g, pile);
        assert_eq!(standing.len(), 1);
        let first = standing[0];
        g.pick_object(first);
        for card in earlier {
            assert_eq!(g.s.object(card).zone(), Zone::Exile);
        }
        let taken = pile.map(|card| g.s.object(card).zone() == Zone::Graveyard);
        assert_ne!(taken[0], taken[1], "one card of the pile pays");
        picked_itself.push(g.s.object(first).zone() == Zone::Graveyard);
        g.pass_both();
    }
    assert!(
        picked_itself.contains(&true) && picked_itself.contains(&false),
        "{picked_itself:?}"
    );
}

#[test]
fn a_player_who_may_look_at_a_face_down_card_takes_that_card() {
    let mut g = game();
    let vault = g.give(g.them, VAULT.name, Zone::Battlefield);
    for _ in 0..4 {
        let pile = face_down_pile(&mut g, vault);
        g.s.look(&mut Sink::off(), g.me, pile.into_iter().collect());
        let one = g.give(g.me, ONE.name, Zone::Hand);
        g.pick(cast(one));
        g.pick_object(pile[1]);
        let zones = pile.map(|card| g.s.object(card).zone());
        assert_eq!(zones, [Zone::Exile, Zone::Graveyard]);
        g.pass_both();
    }
}

/// Both cards of one pile pay a cost of two, and the game keeps the piles of other events apart.
#[test]
fn two_picks_of_one_pile_take_two_cards_of_it() {
    let mut g = game();
    let vault = g.give(g.them, VAULT.name, Zone::Battlefield);
    let kept = face_down_pile(&mut g, vault);
    let pile = face_down_pile(&mut g, vault);
    let two = g.give(g.me, TWO.name, Zone::Hand);
    g.pick(cast(two));
    assert_eq!(offered_of(&mut g, pile).len(), 2);
    g.pick_object(pile[0]);
    assert_eq!(offered_of(&mut g, kept).len(), 1);
    g.pick_object(pile[1]);
    assert_eq!(
        pile.map(|card| g.s.object(card).zone()),
        [Zone::Graveyard; 2]
    );
    assert_eq!(kept.map(|card| g.s.object(card).zone()), [Zone::Exile; 2]);
}

/// A spell that an opponent owns and that is cast from exile is on the stack as its cost is paid,
/// so it can't be the card that pays.
#[test]
fn a_spell_cast_from_exile_does_not_pay_for_itself() {
    let mut g = game();
    let thief = g.give(g.me, THIEF.name, Zone::Battlefield);
    let stolen = g.on_top(g.them, ONE.name);
    g.main(g.me);
    g.pick(Opt::Activate {
        slot: thief,
        ability: ObjectAbility::own(0),
    });
    g.pass_both();
    assert_eq!(g.s.object(stolen).zone(), Zone::Exile);
    assert!(!g.offers_cast(stolen), "it is the only card there");
    let other = g.give(g.them, LAND.name, Zone::Exile);
    assert!(g.offers_cast(stolen));
    g.pick(cast(stolen));
    assert_eq!(g.s.object(other).zone(), Zone::Graveyard);
}

/// A replacement that keeps the card in exile leaves the cost paid. The card is a new object there
/// (CR 406.7), face up, and no longer one of the pile it was exiled with.
#[test]
fn a_card_kept_in_exile_has_paid_and_is_a_new_object() {
    let mut g = game();
    let vault = g.give(g.them, VAULT.name, Zone::Battlefield);
    g.give(g.them, WARD.name, Zone::Battlefield);
    let pile = face_down_pile(&mut g, vault);
    let before = pile.map(|card| g.s.object_ref(card));
    let one = g.give(g.me, ONE.name, Zone::Hand);
    g.pick(cast(one));
    assert_eq!(g.s.stack().len(), 1);
    assert_eq!(pile.map(|card| g.s.object(card).zone()), [Zone::Exile; 2]);
    let (moved, stayed): (Vec<_>, Vec<_>) =
        before.into_iter().partition(|&card| !g.s.is_current(card));
    assert_eq!((moved.len(), stayed.len()), (1, 1));
    assert!(!g.s.object(moved[0].slot).face().is_face_down());
    assert!(g.s.object(stayed[0].slot).face().is_face_down());
    assert_eq!(g.s.exiled_face_down_with(stayed[0].slot).count(), 1);
}
