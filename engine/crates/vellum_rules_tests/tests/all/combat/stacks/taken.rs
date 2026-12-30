//! "If damage would be dealt to any creature, you may have that damage dealt to you instead"
//! ([`vellum_card::Rewrite::MayBeDealtToYou`]) where a stack of tokens is dealt the damage.

use vellum_card::effect::build::may_take_damage_to_creatures;
use vellum_card::{FaceIx, Objects, Recipients};
use vellum_kernel::state::{Continuous, DamageEffect, Duration};

use super::*;

static OFFER: CardDef = vellum_card::definition::card(
    "Test Offer",
    &[Face::EMPTY
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&may_take_damage_to_creatures())])],
);
/// "At the beginning of your end step, each creature deals 1 damage to each creature."
static BRAWL: CardDef = vellum_card::definition::card(
    "Test Brawl",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(
                &Effect::DealDamageFrom {
                    from: EACH_CREATURE,
                    to: &Recipients::Permanents(EACH_CREATURE),
                    amount: Amount::Fixed(1),
                },
            ),
        ])],
);
static GIANT: CardDef = vellum_card::definition::card(
    "Test Giant",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(6, 20)],
);
const EACH_CREATURE: Objects = Objects::All {
    zone: vellum_card::Zone::Battlefield,
    filter: vellum_card::Filter::Types(Types::CREATURE),
};
static CARDS: CardTable = CardTable::new(&[&LAND, &KNIGHT_TOKEN, &OFFER, &BRAWL, &GIANT]);
const CARDS_DECK: &Decklist = &[
    (54, "Plains"),
    (2, "Test Offer"),
    (2, "Test Brawl"),
    (2, "Test Giant"),
];

/// A game in which the attacking player may be dealt the damage of any creature this turn.
fn game() -> LargeGame {
    let mut g = LargeGame::with(&CARDS, CARDS_DECK, 1);
    let you = g.attacker;
    let effect = DamageEffect::new(FaceIx::FRONT, None, 0, 0, you);
    let card = g.t.index_named(OFFER.name).unwrap();
    g.s.start_effect(card, Continuous::Damage(you, effect), Duration::EndOfTurn)
        .unwrap();
    g
}

/// Answers each question about a creature with yes until `asked` of them were, then with no, and
/// returns the amounts asked about until `done`.
fn answers(g: &mut LargeGame, taken: usize, done: fn(&LargeGame) -> bool) -> Vec<u16> {
    let mut asked = Vec::new();
    while !done(g) {
        let Step::Decide(d) = g.step() else {
            panic!("the game ended");
        };
        if done(g) {
            break;
        }
        if d.kind == DecisionKind::YesNo {
            let answer = if asked.len() < taken {
                Opt::Yes
            } else {
                Opt::No
            };
            asked.push(d.prompt.count);
            g.pick(DecisionKind::YesNo, answer);
        } else {
            apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
        }
    }
    asked
}

/// Each of three tokens is dealt 1 damage by each of the three and by the giant: 4 in all, asked
/// about once for each.
#[test]
fn each_token_is_asked_about_with_the_damage_of_every_source() {
    let mut g = game();
    let you = g.attacker;
    g.put_card(you, BRAWL.name);
    g.put_card(you, GIANT.name);
    g.put_token_stack(you, &KNIGHT_TOKEN, 3);
    let turn = |g: &LargeGame| g.s.turn().active() != g.attacker;
    let asked = answers(&mut g, 1, turn);
    assert_eq!(asked, [4, 4, 4, 4]);
    assert_eq!(g.s.player(you).life(), 16);
}

/// Twenty tokens deal 1 damage to each of the twenty. That many are asked about together.
#[test]
fn a_large_stack_is_asked_about_once_for_all_of_its_damage() {
    for (taken, left) in [(1, 100), (0, 500)] {
        let mut g = game();
        let you = g.attacker;
        g.s.board().set_life(you, 500);
        g.put_card(you, BRAWL.name);
        g.put_token_stack(you, &KNIGHT_TOKEN, 20);
        let turn = |g: &LargeGame| g.s.turn().active() != g.attacker;
        assert_eq!(answers(&mut g, taken, turn), [400]);
        assert_eq!(g.s.player(you).life(), left);
    }
}
