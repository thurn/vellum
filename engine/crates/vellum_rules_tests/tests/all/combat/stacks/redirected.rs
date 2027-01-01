//! The next few damage that is dealt to something else ([`vellum_card::Rewrite::RedirectNext`])
//! where a stack of tokens deals or is dealt the damage: each token's damage counts.

use vellum_card::effect::build::redirect_next_to_any_target;
use vellum_card::{DamageInstruction, FaceIx, Recipients, TargetSpec};
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::state::{
    Continuous, DamageEffect, Duration, Shield, ShieldFilter, ShieldLimit, ShieldScope, Subject,
    ZoneKey,
};

use super::sources::TORCH;
use super::*;
use crate::facade::ids::Seat;

static DETOUR: CardDef = vellum_card::definition::card(
    "Test Detour",
    &[Face::EMPTY
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&redirect_next_to_any_target(3))])],
);
/// A 1/1 with changeling, which has the type that no card of the game names too.
pub(super) static SHIFTER: CardDef = vellum_card::definition::card(
    "Shifter Token",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .subtypes(vellum_card::Subtypes::every(Types::CREATURE))
        .keywords(Keywords::CHANGELING)
        .power_toughness(1, 1)],
);
/// "At the beginning of your end step, this deals 2 damage to each creature and the damage can't be
/// prevented."
static VOLCANO: CardDef = vellum_card::definition::card(
    "Test Volcano",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(
                &Effect::Damage(DamageInstruction::DealDamageUnpreventable {
                    to: Recipients::Permanents(vellum_card::Objects::All {
                        zone: vellum_card::Zone::Battlefield,
                        filter: vellum_card::Filter::Types(Types::CREATURE),
                    }),
                    amount: Amount::Fixed(2),
                }),
            ),
        ])],
);
static CARDS: CardTable = CardTable::new(&[&LAND, &SOLDIER, &TORCH, &DETOUR, &VOLCANO]);
const CARDS_DECK: &Decklist = &[
    (52, "Plains"),
    (4, "Test Torch"),
    (2, "Test Detour"),
    (2, "Test Volcano"),
];

/// A game in which the next 3 damage any source would deal to `you` and their permanents is dealt to
/// `to` instead, by a resolved Test Detour in their graveyard: that card's slot.
fn game(you: fn(&LargeGame) -> Seat, to: fn(&LargeGame) -> Seat) -> (LargeGame, LargeSlot) {
    let mut g = LargeGame::with(&CARDS, CARDS_DECK, 1);
    let (you, to) = (you(&g), to(&g));
    let spell = g.put_card(you, DETOUR.name);
    g.s.move_object(&mut Sink::off(), spell, Zone::Graveyard, Place::Top)
        .unwrap();
    let effect = DamageEffect::new(FaceIx::FRONT, None, 0, 0, you).with_left(3);
    let card = g.t.index_named(DETOUR.name).unwrap();
    let redirect = Continuous::DamageTo(Subject::Player(to), effect);
    g.s.start_effect(card, redirect, Duration::EndOfTurn)
        .unwrap();
    (g, spell)
}

fn life(g: &LargeGame, player: Seat) -> i64 {
    g.s.player(player).life()
}

#[test]
fn a_stack_of_attackers_uses_the_redirection_up_together() {
    let (mut g, _) = game(LargeGame::defender, |g| g.attacker);
    let (a, defender) = (g.attacker, g.defender());
    let stack = g.put_token_stack(a, &SOLDIER, 5);
    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::AttackAll(stack));
    g.finish_attackers();
    assert_eq!(g.pass_until_end_of_combat_or_over(), None);
    assert_eq!((life(&g, a), life(&g, defender)), (17, 18));
}

/// Redirected first, 3 of the 5 damage leaves two tokens that deal 1 and 2 more each.
#[test]
fn a_token_whose_damage_was_redirected_adds_nothing_to_the_rest() {
    let (mut g, spell) = game(LargeGame::defender, |g| g.attacker);
    let (a, defender) = (g.attacker, g.defender());
    g.put_card(a, TORCH.name);
    let stack = g.put_token_stack(a, &SOLDIER, 5);
    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::AttackAll(stack));
    g.finish_attackers();
    while let Step::Decide(d) = g.step()
        && d.kind != DecisionKind::ChooseObject
    {
        apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
    }
    g.pick(DecisionKind::ChooseObject, Opt::Object(spell));
    assert_eq!(g.pass_until_end_of_combat_or_over(), None);
    assert_eq!((life(&g, a), life(&g, defender)), (17, 14));
}

/// Each token of a stack that is dealt damage uses the redirection up for its own, though the
/// damage can't be prevented: the first token is dealt none, and the second 1 of its 2 damage.
#[test]
fn unpreventable_damage_to_a_stack_is_redirected_one_token_after_another() {
    let (mut g, _) = game(|g| g.attacker, LargeGame::defender);
    let (a, defender) = (g.attacker, g.defender());
    g.put_card(a, VOLCANO.name);
    g.put_token_stack(a, &SOLDIER, 5);
    while let Step::Decide(_) = g.step()
        && g.s.turn().active() == a
    {
        apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0));
    }
    assert_eq!(life(&g, defender), 17);
    let left = g.s.zone(ZoneKey::Of(a, Zone::Battlefield));
    let soldiers = left.filter(|slot| g.s.definition_name(&g.t, slot) == SOLDIER.name);
    assert_eq!(g.s.each_token(soldiers).count().to_u64(), 1);
}

/// "The next time a creature of the chosen type would deal damage to you" is one of the tokens, whose
/// 1 damage is prevented, and the other four deal theirs.
#[test]
fn a_shield_from_creatures_of_a_type_prevents_the_damage_of_one_token() {
    let mut g = LargeGame::with(&CARDS, CARDS_DECK, 1);
    let (a, defender) = (g.attacker, g.defender());
    let stack = g.put_token_stack(a, &SHIFTER, 5);
    let shield = Shield {
        limit: ShieldLimit::NextTime,
        scope: ShieldScope::To,
        filter: ShieldFilter::OfCreatureType(None),
    };
    let card = g.t.index_named(DETOUR.name).unwrap();
    let effect = Continuous::Prevent(Subject::Player(defender), shield);
    g.s.start_effect(card, effect, Duration::EndOfTurn).unwrap();
    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::AttackAll(stack));
    g.finish_attackers();
    assert_eq!(g.pass_until_end_of_combat_or_over(), None);
    assert_eq!(life(&g, defender), 16);
}
