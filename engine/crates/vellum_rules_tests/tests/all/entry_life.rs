//! "As this enters, pay any amount of life" ([`Rewrite::PayLifeAsEnters`]) and "the life paid as this
//! entered" ([`PaidAmount::EntryLifePaid`]), read here as life gained.
//!
//! [`Rewrite::PayLifeAsEnters`]: vellum_card::Rewrite::PayLifeAsEnters

use vellum_card::prelude::{
    Ability, Amount, CardDef, Cost, Effect, Face, Governed, ManaCost, Objects, PaidAmount,
    PlayerRules, Players, Replacement, RuleChange, Trigger, Types, When, card, you,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::Purpose;
use crate::facade::replacement::event::{self, Reason};
use crate::facade::state::Zone;
use crate::facade::{
    Candidates, CardTable, Choice, DecisionKind, Decklist, Opt, Profile, Replay, Scratch, apply,
};

const GAIN_LIFE_PAID: Effect = Effect::GainLife {
    player: you(),
    amount: Amount::Paid(PaidAmount::EntryLifePaid(Objects::This)),
};

/// It pays life as it enters, gains that much for {0}, and gains it again as it dies.
static VAULT: CardDef = card(
    "Test Vault",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::replacing(&Replacement::pay_life_as_enters()),
            Ability::activated(Cost::mana(ManaCost::NONE)).effect(&GAIN_LIFE_PAID),
            Ability::triggered(&Trigger::DIES).effect(&GAIN_LIFE_PAID),
        ])],
);
/// "Your life total can't change."
static STEADY: CardDef = card(
    "Test Steady",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LIFE_CANT_CHANGE),
            when: When::AsUsual,
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &VAULT, &STEADY]);
const DECK: &Decklist = &[(40, LAND.name), (10, VAULT.name), (10, STEADY.name)];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// The player to act casts the vault, which resolves up to its question.
fn cast_vault(g: &mut Game) -> crate::facade::Slot {
    let me = g.me;
    let vault = g.give(me, VAULT.name, Zone::Hand);
    g.pick(cast(vault));
    g.pass_both();
    vault
}

/// The vault's controller activates its ability, which waits on the stack.
fn activate(g: &mut Game, vault: crate::facade::Slot) {
    let d = g.current();
    let choice = (0..d.len())
        .map(Choice::at)
        .find(|&c| {
            matches!(d.candidates.option(c), Some(Opt::Activate { slot, .. }) if slot == vault)
        })
        .expect("the ability is offered");
    g.choose(choice);
}

fn life(g: &Game) -> i16 {
    g.s.player(g.me).life()
}

#[test]
fn any_amount_up_to_the_life_total_is_paid_and_remembered() {
    for paid in [0_u8, 1, 7] {
        let mut g = game();
        let vault = cast_vault(&mut g);
        let question = g.current();
        assert_eq!(question.prompt.purpose, Purpose::PayAnyLife);
        assert_eq!((question.player, question.len()), (g.me, 21));
        g.pick(Opt::Number(paid));
        assert_eq!(life(&g), 20 - i16::from(paid));
        activate(&mut g, vault);
        g.pass_both();
        assert_eq!(life(&g), 20);
    }
}

/// The activated ability keeps the number as the source leaves, and so does the one that triggers
/// as it dies.
#[test]
fn abilities_of_a_source_that_has_left_read_the_life_paid() {
    let mut g = game();
    let vault = cast_vault(&mut g);
    g.pick(Opt::Number(6));
    activate(&mut g, vault);
    let mut x = Scratch::new();
    event::move_one(
        &mut g.s,
        &g.t,
        &mut x.events,
        vault,
        Zone::Graveyard,
        Reason::Effect,
    )
    .unwrap();
    assert_eq!(life(&g), 14);
    assert_eq!(g.current().kind, DecisionKind::TriggerOrder);
    g.choose(Choice(0));
    // The triggered ability goes on the stack above the activated one.
    g.pass_both();
    assert_eq!(life(&g), 20);
    g.pass_both();
    assert_eq!(life(&g), 26);
}

/// The vault that enters after leaving is a new object, which paid only what it paid now.
#[test]
fn two_vaults_each_remember_their_own_payment() {
    let mut g = game();
    let first = cast_vault(&mut g);
    g.pick(Opt::Number(5));
    let second = cast_vault(&mut g);
    // The first payment is gone from the life the second may take.
    assert_eq!(g.current().len(), 16);
    g.pick(Opt::Number(2));
    assert_eq!(life(&g), 13);
    activate(&mut g, second);
    g.pass_both();
    assert_eq!(life(&g), 15);
    activate(&mut g, first);
    g.pass_both();
    assert_eq!(life(&g), 20);
}

#[test]
fn a_player_whose_life_total_cant_change_isnt_asked() {
    let mut g = game();
    let me = g.me;
    g.give(me, STEADY.name, Zone::Battlefield);
    let vault = cast_vault(&mut g);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(g.s.object(vault).zone(), Zone::Battlefield);
    assert_eq!(life(&g), 20);
}

/// More amounts than one decision lists are asked as a range, whose answer is the amount.
#[test]
fn a_high_life_total_is_asked_as_a_range() {
    let mut g = game();
    let me = g.me;
    g.s.board().set_life(me, 200);
    let vault = cast_vault(&mut g);
    let question = g.current();
    assert_eq!(question.candidates, Candidates::NumberRange(200));
    let mut x = Scratch::new();
    apply(&mut g.s, &g.t, &mut x, &mut Replay, Choice::Number(150));
    assert_eq!(life(&g), 50);
    activate(&mut g, vault);
    g.pass_both();
    assert_eq!(life(&g), 200);
}
