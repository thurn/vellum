//! Empower Jace creates a Jace token only for a player who controls none, and puts loyalty
//! counters on one Jace token that player controls (see CR 701.71a).

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{BEAR, Game};
use super::stacks::{
    cast_the_spell, large_game_of, put_token_stack_on_battlefield, refresh_and_decide,
};
use crate::facade::ids::Seat;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile, Slot};

const fn sorcery(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::SORCERY,
        has_mana_cost: true,
        abilities,
        ..Face::EMPTY
    }
}

/// "Empower Jace 2."
static SPELL: CardDef = card(
    "Test Empower",
    &[sorcery(&[
        Ability::spell().effect(&empower_jace(Amount::Fixed(2)))
    ])],
)
.creating(&[&JACE_TOKEN]);

/// "Empower Jace X." for {X}.
static SPELL_X: CardDef = card(
    "Test Empower X",
    &[sorcery(&[Ability::spell().effect(&empower_jace(Amount::X))]).cost(mana("{X}"))],
)
.creating(&[&JACE_TOKEN]);

/// "This spell deals 5 damage to target creature. Empower Jace X, where X is the amount of excess
/// damage dealt this way."
static SPELL_EXCESS: CardDef = card(
    "Test Empower Excess",
    &[sorcery(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            Effect::Keyword(&KeywordEffect::EmpowerJace(Amount::ExcessDamage(target()))),
        ]))])],
)
.creating(&[&JACE_TOKEN]);

/// A Jace planeswalker card, which is no token.
static JACE_CARD: CardDef = card(
    "Test Jace",
    &[Face {
        types: Types::PLANESWALKER,
        has_mana_cost: true,
        ..Face::EMPTY
    }
    .subtypes(Subtypes::of(&[Subtype::Jace]))
    .loyalty(3)],
);

static CARDS: CardTable =
    CardTable::new(&[&LAND, &SPELL, &SPELL_X, &SPELL_EXCESS, &JACE_CARD, &BEAR]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (3, "Test Empower"),
    (1, "Test Empower X"),
    (1, "Test Empower Excess"),
    (1, "Test Jace"),
    (1, "Test Bear"),
];

const LARGE_DECK: &Decklist = &[(56, "Test Land"), (4, "Test Empower")];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Casts the card named `name` from `me`'s hand and lets it resolve.
fn cast(g: &mut Game, name: &str) {
    let slot = g.give(g.me, name, Zone::Hand);
    g.pick(Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    });
    g.pass_both();
}

/// Creates a Jace token with `loyalty` counters for `player`. `current` brings what the layers give
/// each permanent up to date without a state-based action, which would remove the new token.
fn give_token(g: &mut Game, player: Seat, loyalty: u8) -> Slot {
    g.current();
    let before = tokens(g, player);
    let what = vellum_rules::zones::tokens::predefined(&g.t, &JACE_TOKEN);
    let mut game = vellum_rules::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    vellum_rules::zones::tokens::create(
        &mut game,
        player,
        what,
        1,
        vellum_rules::zones::tokens::TokenEntry::default(),
    )
    .unwrap();
    g.current();
    let slot = tokens(g, player)
        .into_iter()
        .find(|slot| !before.contains(slot))
        .expect("the token entered");
    g.s.board()
        .set_counters(slot, CounterKind::Loyalty, loyalty)
        .unwrap();
    slot
}

/// The Jace tokens `player` controls.
fn tokens(g: &Game, player: Seat) -> Vec<Slot> {
    g.s.battlefield()
        .iter()
        .copied()
        .filter(|&slot| {
            g.s.controller(slot) == player && g.s.definition_name(&g.t, slot) == JACE_TOKEN.name
        })
        .collect()
}

fn loyalty(g: &Game, slot: Slot) -> u32 {
    g.s.counters_of(slot, CounterKind::Loyalty).into()
}

/// Neither a Jace card of the player's own nor an opponent's Jace token is a Jace token they
/// control, so a new one is created and gets the counters.
#[test]
fn a_player_with_no_jace_token_of_their_own_creates_one() {
    let mut g = game();
    let them = g.them;
    let printed = g.give(g.me, JACE_CARD.name, Zone::Battlefield);
    let theirs = give_token(&mut g, them, 1);
    cast(&mut g, SPELL.name);
    assert_eq!(g.decide().kind, DecisionKind::Priority);
    let mine = tokens(&g, g.me);
    assert_eq!(mine.len(), 1);
    assert_eq!(loyalty(&g, mine[0]), 2);
    assert_eq!(loyalty(&g, printed), 3);
    assert_eq!(loyalty(&g, theirs), 1);
}

#[test]
fn a_second_empower_adds_to_the_same_token_and_asks_nothing() {
    let mut g = game();
    cast(&mut g, SPELL.name);
    cast(&mut g, SPELL.name);
    assert_eq!(g.decide().kind, DecisionKind::Priority);
    let mine = tokens(&g, g.me);
    assert_eq!(mine.len(), 1);
    assert_eq!(loyalty(&g, mine[0]), 4);
}

#[test]
fn a_player_with_two_jace_tokens_chooses_one() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let first = give_token(&mut g, me, 1);
    let second = give_token(&mut g, me, 5);
    let theirs = give_token(&mut g, them, 3);
    cast(&mut g, SPELL.name);
    let decision = g.decide();
    assert_eq!(decision.kind, DecisionKind::ChooseObject);
    assert_eq!(decision.prompt.purpose, Purpose::EmpowerJace);
    assert_eq!(decision.player, g.me);
    assert_eq!(decision.len(), 2, "{decision:?}");
    g.pick_object(second);
    assert_eq!(loyalty(&g, second), 7);
    assert_eq!(loyalty(&g, first), 1);
    assert_eq!(loyalty(&g, theirs), 3);
    assert_eq!(tokens(&g, g.me).len(), 2);
}

/// A token with no loyalty is put into the graveyard once the spell has resolved (see CR 704.5i).
#[test]
fn empowering_by_zero_leaves_no_token() {
    let mut g = game();
    // With no mana, only X = 0 can be paid.
    cast(&mut g, SPELL_X.name);
    assert_eq!(g.decide().kind, DecisionKind::Priority);
    assert!(tokens(&g, g.me).is_empty());
}

#[test]
fn empowering_by_x_puts_the_number_announced() {
    let mut g = game();
    let me = g.me;
    let slot = g.give(me, SPELL_X.name, Zone::Hand);
    g.s.add_mana(me, None, ManaColor::Blue, 3).unwrap();
    g.current();
    g.pick(Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    });
    assert_eq!(g.current().kind, DecisionKind::X);
    g.pick(Opt::Number(3));
    g.pass_both();
    let mine = tokens(&g, me);
    assert_eq!(mine.len(), 1);
    assert_eq!(loyalty(&g, mine[0]), 3);
}

/// Five damage to a 2/2 is three more than it takes to destroy it (see CR 120.4a).
#[test]
fn empowering_by_excess_damage_counts_what_the_same_spell_dealt() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let bear = g.give(them, BEAR.name, Zone::Battlefield);
    let slot = g.give(me, SPELL_EXCESS.name, Zone::Hand);
    g.pick(Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    });
    if g.decide().kind == DecisionKind::Target {
        g.pick_object(bear);
    }
    g.pass_both();
    let mine = tokens(&g, me);
    assert_eq!(mine.len(), 1);
    assert_eq!(loyalty(&g, mine[0]), 3);
}

/// Two identical tokens share one place in a large game, and only one of them is empowered.
#[test]
fn one_token_of_a_stack_gets_the_counters() {
    let (t, mut s) = large_game_of(&CARDS, LARGE_DECK);
    let me = refresh_and_decide(&t, &mut s).player;
    let stack = put_token_stack_on_battlefield(&t, &mut s, me, &JACE_TOKEN, 2);
    s.board()
        .set_counters(stack, CounterKind::Loyalty, 1)
        .unwrap();
    cast_the_spell(&t, &mut s, SPELL.name, stack);
    let mut found: Vec<_> = (s.battlefield().iter())
        .map(|&slot| {
            (
                s.counters_of(slot, CounterKind::Loyalty),
                s.multiplicity(slot),
            )
        })
        .collect();
    found.sort_unstable();
    assert_eq!(found, [(1, 1), (3, 1)]);
}
