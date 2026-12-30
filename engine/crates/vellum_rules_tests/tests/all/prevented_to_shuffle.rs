//! "If this creature would deal combat damage to a creature, prevent that damage and that creature's
//! owner shuffles it into their library" ([`Rewrite::PreventAndShuffleIntoLibrary`]), of a stack of
//! identical tokens: only the tokens that would be dealt the damage are shuffled away.
//!
//! [`Rewrite::PreventAndShuffleIntoLibrary`]: vellum_card::Rewrite::PreventAndShuffleIntoLibrary

use vellum_card::effect::build::{creature, permanents};
use vellum_card::prelude::{Governed, RuleChange, When, card};
use vellum_card::{DamageMatch, Filter, Objects, Recipients, Replacement};

use vellum_kernel::UnsignedNumber as _;

use super::stacks::{large_game_of, put_token_stack_on_battlefield, refresh_and_decide};
use crate::facade::card::{Ability, CardDef, Face, Players, Types};
use crate::facade::replacement::event::Recipient;
use crate::facade::state::Zone;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, GameTable, Large, Opt, Replay, Scratch, State,
    TurnStep, apply,
};

const fn body(power: i8, toughness: i8) -> Face {
    Face {
        types: Types::CREATURE,
        power: Some(power),
        toughness: Some(toughness),
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

static SHUFFLER: CardDef = card(
    "Test Shuffler",
    &[Face {
        abilities: &[Ability::replacing(
            &Replacement::prevents_damage_to_shuffle(&DamageMatch {
                source: Filter::OneOf(&Objects::This),
                to: Some(Recipients::Permanents(permanents(creature()))),
                combat: Some(true),
            }),
        )],
        ..body(2, 9)
    }],
);
/// "Damage can't be prevented."
static UNPREVENTABLE: CardDef = card(
    "Test Unpreventable",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::PreventDamage { combat_only: false },
            when: When::Never,
        })],
        ..Face::EMPTY
    }],
);
static SMALL: CardDef = card("Test Small", &[body(0, 1)]);
static TOUGH: CardDef = card("Test Tough", &[body(0, 3)]);
static LAND: CardDef = CardDef {
    tokens: &[&SMALL, &TOUGH],
    ..card(
        "Test Shuffle Land",
        &[Face {
            types: Types::LAND,
            ..Face::EMPTY
        }],
    )
};
static CARDS: CardTable = CardTable::new(&[&LAND, &SHUFFLER, &UNPREVENTABLE, &SMALL, &TOUGH]);
const DECK: &Decklist = &[(52, LAND.name), (4, SHUFFLER.name), (4, UNPREVENTABLE.name)];

/// How many tokens called `token` are on the battlefield, and how much damage is marked on them.
fn left(t: &GameTable, s: &State<Large>, token: &CardDef) -> (u64, u64) {
    let (mut left, mut damage) = (0, 0);
    let tokens = s
        .in_zone(Zone::Battlefield)
        .filter(|slot| s.name(t, slot) == token.name);
    for slot in tokens.sorted(|slot| slot) {
        left += s.multiplicity(slot);
        damage += s.object(slot).damage().to_u64();
    }
    (left, damage)
}

/// Has a Test Shuffler deal 2 combat damage to a stack of three tokens of `token`.
fn dealt_to_a_stack(token: &'static CardDef) -> (u64, u64) {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let me = s.turn().active();
    let stack = put_token_stack_on_battlefield(&t, &mut s, me, token, 3);
    let shuffler = put_token_stack_on_battlefield(&t, &mut s, me, &SHUFFLER, 1);
    let mut x = Scratch::new();
    crate::facade::continuous::layers::refresh(&mut s, &t, &mut x.events).unwrap();
    let (source, to) = (
        s.object_ref(shuffler),
        Recipient::Permanent(s.object_ref(stack)),
    );
    let mut game = crate::facade::game::Game::new(&mut s, &t, &mut x.events);
    let dealt = crate::facade::combat::damage::deal(&mut game, source, to, 2_u8.into(), true);
    assert_eq!(dealt.unwrap(), 0_u8.into());
    left(&t, &s, token)
}

/// A Test Shuffler attacks and each of three tokens of `token` blocks it. All its damage goes to the
/// first. `unpreventable` says whether damage can be prevented.
fn blocked_by_three(token: &'static CardDef, unpreventable: bool) -> (u64, u64) {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let me = refresh_and_decide(&t, &mut s).player;
    let them = s.opponents_of(me).sole().unwrap();
    let shuffler = put_token_stack_on_battlefield(&t, &mut s, me, &SHUFFLER, 1);
    if unpreventable {
        put_token_stack_on_battlefield(&t, &mut s, me, &UNPREVENTABLE, 1);
    }
    put_token_stack_on_battlefield(&t, &mut s, them, token, 3);
    s.board().set_sick(shuffler, false);
    let mut x = Scratch::new();
    let mut blocks = 0;
    while s.turn().active() == me && s.turn().step() != TurnStep::EndOfCombat {
        let d = refresh_and_decide(&t, &mut s);
        let named =
            (0..d.len()).find(|&i| d.candidates.option(Choice(i as u16)) != Some(Opt::Done));
        let choice = match d.kind {
            DecisionKind::Attacker => named.unwrap_or(0),
            DecisionKind::Blocker => {
                blocks += usize::from(named.is_some());
                named.unwrap_or(0)
            }
            DecisionKind::Priority => (0..d.len())
                .find(|&i| matches!(d.candidates.option(Choice(i as u16)), Some(Opt::Pass)))
                .expect("a player with priority may pass"),
            _ => 0,
        };
        apply(&mut s, &t, &mut x, &mut Replay, Choice(choice as u16));
    }
    assert!(blocks == 3, "each token blocks");
    assert_eq!(s.object(shuffler).zone(), Zone::Battlefield);
    left(&t, &s, token)
}

/// 2 damage would kill two 0/1 tokens, and would be dealt to one 0/3 token.
#[test]
fn only_the_tokens_that_would_be_dealt_the_damage_are_shuffled_away() {
    assert_eq!(dealt_to_a_stack(&SMALL), (1, 0));
    assert_eq!(dealt_to_a_stack(&TOUGH), (2, 0));
    assert_eq!(blocked_by_three(&TOUGH, false), (2, 0));
}

/// See CR 615.12: "any additional effects they have will take place." The token that was dealt the
/// damage is shuffled away, so none that is left has damage marked on it.
#[test]
fn a_token_dealt_unpreventable_damage_is_shuffled_away() {
    assert_eq!(blocked_by_three(&TOUGH, true), (2, 0));
}
