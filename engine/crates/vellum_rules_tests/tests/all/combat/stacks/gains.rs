//! Each token of a stack with lifelink is a life gain event of its own (see CR 702.15e), those that die
//! to the same combat damage too.

use vellum_card::Replacement;

use super::*;

/// "If you would gain life, you gain that much life plus 1 instead."
pub(super) static BONUS: CardDef = vellum_card::definition::card(
    "Gain Bonus",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::plus_life_gained(
            Players::You,
            1,
        ))])],
);

/// Three 2/2 tokens with lifelink block a 2/2 with deathtouch, which kills two of them. All three
/// dealt their damage, so their controller gains 2 life and 1 more three times.
#[test]
fn blocking_tokens_that_die_gain_life_too() {
    let mut g = LargeGame::new(21);
    let defender = g.defender();
    let viper = g.put_card(g.attacker, "Viper");
    g.put_card(defender, "Gain Bonus");
    let stack = g.put_token_stack(defender, &LIFELINK_TRIGGER_TOKEN, 3);
    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::attack(viper));
    g.finish_attackers();
    loop {
        match g.step() {
            Step::Decide(d) if d.kind == DecisionKind::Blocker => break,
            Step::Decide(_) => apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0)),
            Step::Over(o) => panic!("the game ended before blocks: {o:?}"),
        }
    }
    let blocker = g.s.permanent_at(stack).unwrap();
    let attacker = g.s.permanent_at(viper).unwrap();
    g.s.declare_blocker(blocker);
    g.s.block(blocker, attacker).unwrap();
    assert!(g.pass_until_end_of_combat_or_over().is_none());
    assert_eq!(g.s.multiplicity(stack), 1);
    assert_eq!(g.s.player(defender).life(), 29);
}
