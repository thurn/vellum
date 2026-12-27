//! "You may prevent X of that damage" ([`vellum_card::Rewrite::MayPreventCounted`]) with a stack of
//! tokens that attack: each token is a source, so X of what each deals is prevented, on one answer
//! for them all.

use vellum_kernel::Number as _;

use super::*;

/// "If a source would deal damage to a player, you may prevent X of that damage, where X is the
/// number of enchantments you control."
static WARDER: CardDef = vellum_card::definition::card(
    "Test Warder",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::replacing(
            &Replacement::may_prevent_counted_damage(
                &DamageMatch {
                    to: Some(Recipients::Players(Players::EachPlayer)),
                    ..DamageMatch::ANY
                },
                &Amount::Count(&vellum_card::effect::build::permanents(
                    vellum_card::Filter::All(&[
                        vellum_card::Filter::Types(Types::ENCHANTMENT),
                        vellum_card::effect::build::yours(),
                    ]),
                )),
            ),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static CARDS: CardTable = CardTable::new(&[&LAND, &KNIGHT_TOKEN, &WARDER]);
const CARDS_DECK: &Decklist = &[(56, "Plains"), (4, "Test Warder")];

/// The life of a player who controls the warder and is attacked by five 2/2 tokens of one stack, and
/// how often they were asked.
fn after_five_knights(answer: Opt<Large>) -> (i64, usize) {
    let mut g = LargeGame::with(&CARDS, CARDS_DECK, 1);
    let (attacker, defender) = (g.attacker, g.defender());
    g.put_card(defender, WARDER.name);
    let stack = g.put_token_stack(attacker, &KNIGHT_TOKEN, 5);
    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::AttackAll(stack));
    g.finish_attackers();
    let mut asked = 0;
    loop {
        let Step::Decide(d) = g.step() else {
            panic!("the game ended");
        };
        if g.s.turn().step() == TurnStep::PostcombatMain {
            break;
        }
        if d.kind == DecisionKind::YesNo {
            asked += 1;
            assert_eq!((d.player, d.prompt.count), (defender, 5));
            g.pick(DecisionKind::YesNo, answer);
        } else {
            apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
        }
    }
    (g.s.player(defender).life().to_i64(), asked)
}

#[test]
fn a_stack_is_prevented_x_of_what_each_token_deals() {
    assert_eq!(after_five_knights(Opt::Yes), (15, 1));
    assert_eq!(after_five_knights(Opt::No), (10, 1));
}
