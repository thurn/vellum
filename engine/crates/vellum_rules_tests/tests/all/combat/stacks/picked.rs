//! Two picks from one stack of tokens: as two targets, for two costs of a spell, for two votes of one
//! player, and as the permanents that an effect has a player choose.

use super::*;
use crate::facade::card::{Castings, FaceIx, ObjectAbility};
use crate::facade::state::{TurnStep, ZoneKey};
use vellum_card::DamageInstruction;
use vellum_card::effect::build::{
    choose, choose_cards_among, destroy, except_those, hand_of, may_cast_any_number_of_free,
    nth_target, permanents, permanents_controlled_by, sequence, target, that_player, those,
};
use vellum_card::{Objects, Prompt, Purpose, TargetSpec};

const CREATURE: Filter = Filter::Types(Types::CREATURE);
const CREATURES: Objects = permanents(CREATURE);

static GOBLIN: CardDef = vellum_card::card(
    "Stacked Goblin",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Target creature an opponent controls deals damage equal to its power to another target
/// creature that player controls."
static BREAKING: CardDef = vellum_card::card(
    "Stacked Breaking",
    &[Face {
        types: Types::SORCERY,
        has_mana_cost: true,
        abilities: &[Ability::spell()
            .targeting(&[
                TargetSpec::permanent(Filter::All(&[
                    CREATURE,
                    Filter::Whose(&Players::EachOpponent),
                ])),
                TargetSpec::creature().controlled_by_target(0),
            ])
            .effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
                from: target(),
                to: &Recipients::Permanents(nth_target(1)),
                amount: Amount::Power(target()),
            }))],
        ..Face::EMPTY
    }],
);

/// "As an additional cost to cast this spell, sacrifice a creature and sacrifice a creature."
static TWO_COSTS: CardDef = vellum_card::card(
    "Stacked Two Costs",
    &[Face {
        types: Types::SORCERY,
        has_mana_cost: true,
        additional_cost: &[CostPart::sacrifice(CREATURE), CostPart::sacrifice(CREATURE)],
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        ..Face::EMPTY
    }],
);

/// "{0}: Each player votes for fellowship or aid. For each fellowship vote, the voter chooses a
/// creature they control. Destroy each creature chosen this way."
///
/// "{0}: Choose a creature. Destroy the rest."
///
/// "{0}: Choose two creatures. Destroy them."
///
/// "While voting, you may vote an additional time."
///
/// "{0}: You may cast any number of cards from your hand without paying their mana costs."
static COUNCIL: CardDef = vellum_card::card(
    "Stacked Council",
    &[Face {
        types: Types::ENCHANTMENT,
        has_mana_cost: true,
        abilities: &[
            Ability::activated(Cost::NONE).effect(&Effect::vote(
                &["fellowship", "aid"],
                &sequence(&[
                    Effect::for_each_vote(
                        0,
                        &choose(
                            that_player(),
                            permanents_controlled_by(&Players::ThatPlayer, CREATURE),
                            Prompt::new(Purpose::Choose).most(1),
                        ),
                    ),
                    destroy(those()),
                ]),
            )),
            Ability::activated(Cost::NONE).effect(&sequence(&[
                choose(you(), CREATURES, Prompt::new(Purpose::Choose).most(1)),
                destroy(except_those(&CREATURES)),
            ])),
            Ability::activated(Cost::NONE).effect(&sequence(&[
                choose_cards_among(you(), CREATURES, 2),
                destroy(those()),
            ])),
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::MayVoteAgain,
                when: When::AsUsual,
            }),
            Ability::activated(Cost::NONE)
                .effect(&may_cast_any_number_of_free(you(), hand_of(&Players::You))),
        ],
        ..Face::EMPTY
    }],
);

/// "If this permanent would enter, sacrifice two creatures instead. If you do, put it onto the
/// battlefield. If you don't, put it into its owner's graveyard."
const PAID_ENTRY: Face = Face {
    has_mana_cost: true,
    abilities: &[Ability::replacing(&Replacement::enters_unless(
        &CostPart::sacrifice_n(CREATURE, 2),
    ))],
    ..Face::EMPTY
};

static VALE: CardDef = vellum_card::card(
    "Stacked Vale",
    &[Face {
        types: Types::LAND,
        has_mana_cost: false,
        ..PAID_ENTRY
    }],
);

static SHRINE: CardDef = vellum_card::card(
    "Stacked Shrine",
    &[Face {
        types: Types::ENCHANTMENT,
        ..PAID_ENTRY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &GOBLIN, &BREAKING, &TWO_COSTS, &COUNCIL, &VALE, &SHRINE,
]);
const DECK: &Decklist = &[
    (54, LAND.name),
    (1, GOBLIN.name),
    (1, BREAKING.name),
    (1, TWO_COSTS.name),
    (1, COUNCIL.name),
    (1, VALE.name),
    (1, SHRINE.name),
];

/// The first player's main phase.
fn main_phase() -> LargeGame {
    let mut g = LargeGame::with(&CARDS, DECK, 3);
    let me = g.attacker;
    let mut board = g.s.board();
    board.set_step(TurnStep::PrecombatMain);
    board.set_priority(me);
    g
}

/// Puts `card` in the first player's hand and returns the option to cast it.
fn cast(g: &mut LargeGame, card: &CardDef) -> Opt<Large> {
    let me = g.attacker;
    let hand = g.s.zone(ZoneKey::Of(me, Zone::Hand)).sorted(|slot| slot);
    let mut mine = hand.into_iter().chain(g.s.library(me).iter().copied());
    let spell = mine
        .find(|&slot| g.s.definition_name(&g.t, slot) == card.name)
        .expect("the spell");
    g.s.move_object(&mut Sink::off(), spell, Zone::Hand, Place::Top)
        .unwrap();
    Opt::cast(spell, FaceIx::FRONT, Castings::NONE)
}

fn offers(g: &mut LargeGame, option: Opt<Large>) -> bool {
    LargeGame::options(&g.expect(DecisionKind::Priority)).contains(&option)
}

/// Answers with `answer` until a player has priority with nothing on the stack. Without an answer
/// the first candidate is taken.
pub(super) fn resolve(
    g: &mut LargeGame,
    mut answer: impl FnMut(&LargeGame, &Decision<Large>) -> Option<Choice>,
) {
    for _ in 0..100 {
        let Step::Decide(d) = g.step() else {
            panic!("the game ended");
        };
        if d.kind == DecisionKind::Priority && g.s.stack().is_empty() {
            return;
        }
        let choice = answer(g, &d).unwrap_or(Choice(0));
        apply(&mut g.s, &g.t, &mut g.x, &mut Replay, choice);
    }
    panic!("the stack never emptied");
}

fn goblins(g: &LargeGame) -> u64 {
    let slots = (g.s.in_zone(Zone::Battlefield))
        .filter(|slot| g.s.definition_name(&g.t, slot) == GOBLIN.name);
    g.s.each_token(slots).count()
}

#[test]
fn two_tokens_of_a_stack_are_two_targets() {
    for count in [1, 2, 3] {
        let mut g = main_phase();
        let them = g.defender();
        g.put_token_stack(them, &GOBLIN, count);
        let cast = cast(&mut g, &BREAKING);
        assert_eq!(offers(&mut g, cast), count > 1, "{count} tokens");
        if count > 1 {
            g.pick(DecisionKind::Priority, cast);
            resolve(&mut g, |_, _| None);
            assert_eq!(goblins(&g), count - 1);
        }
    }
}

#[test]
fn two_tokens_of_a_stack_pay_for_two_sacrifices() {
    for count in [1, 2, 3] {
        let mut g = main_phase();
        let me = g.attacker;
        g.put_token_stack(me, &GOBLIN, count);
        let cast = cast(&mut g, &TWO_COSTS);
        assert_eq!(offers(&mut g, cast), count > 1, "{count} tokens");
        if count > 1 {
            g.pick(DecisionKind::Priority, cast);
            resolve(&mut g, |_, _| None);
            assert_eq!(goblins(&g), count - 2);
        }
    }
}

/// How many of three Goblins in one stack are left once the Council's ability at `ability` has
/// resolved, with each question answered by `answer`.
fn left_of_three(
    ability: u16,
    answer: impl FnMut(&LargeGame, &Decision<Large>) -> Option<Choice>,
) -> u64 {
    let mut g = main_phase();
    let me = g.attacker;
    let slot = g.put_card(me, COUNCIL.name);
    g.put_token_stack(me, &GOBLIN, 3);
    let ability = ObjectAbility::own(ability.try_into().unwrap());
    g.pick(DecisionKind::Priority, Opt::Activate { slot, ability });
    resolve(&mut g, answer);
    goblins(&g)
}

/// A player who votes twice for fellowship may choose the same token twice or two of them.
#[test]
fn two_votes_choose_one_token_or_two() {
    for same in [true, false] {
        let mut first: Option<LargeSlot> = None;
        let left = left_of_three(0, |g, d| {
            if d.prompt.purpose == Purpose::Vote && d.player != g.attacker {
                return Some(Choice(1));
            }
            if d.prompt.purpose != Purpose::Choose {
                return None;
            }
            // The first choice has one candidate and is taken unasked. The second tells the token it
            // took from the two others.
            assert_eq!(d.len(), 2, "one token chosen, and the stack of the others");
            let alone = (0..2)
                .filter_map(|i| Some((i, d.candidates.object(Choice(i))?)))
                .find(|&(_, slot)| g.s.multiplicity(slot) == 1);
            let (at, slot) = alone?;
            first = Some(slot);
            Some(Choice(if same { at } else { 1 - at }))
        });
        assert!(first.is_some(), "the second choice was asked");
        assert_eq!(left, if same { 2 } else { 1 }, "same: {same}");
    }
}

#[test]
fn a_player_who_keeps_one_creature_keeps_one_token() {
    assert_eq!(left_of_three(1, |_, _| None), 1);
}

#[test]
fn a_player_who_chooses_two_creatures_chooses_two_tokens() {
    assert_eq!(left_of_three(2, |_, _| None), 1);
}

/// A spell cast as an ability resolves is answered by another loop than one cast with priority.
#[test]
fn a_spell_cast_as_an_ability_resolves_targets_one_token() {
    let mut g = main_phase();
    let (me, them) = (g.attacker, g.defender());
    let slot = g.put_card(me, COUNCIL.name);
    g.put_token_stack(them, &GOBLIN, 3);
    cast(&mut g, &BREAKING);
    let ability = ObjectAbility::own(4);
    g.pick(DecisionKind::Priority, Opt::Activate { slot, ability });
    resolve(&mut g, |_, d| {
        let cast = |option: &Opt<Large>| matches!(option, Opt::Cast { .. });
        let at = LargeGame::options(d).iter().position(cast)?;
        (d.kind == DecisionKind::CastOffer).then_some(Choice(at as u16))
    });
    assert_eq!(goblins(&g), 2);
}

/// A land asks before it is put onto the battlefield, and another permanent as its spell resolves.
#[test]
fn two_tokens_of_a_stack_pay_for_a_permanent_to_enter() {
    for (card, is_land) in [(&VALE, true), (&SHRINE, false)] {
        for (count, left) in [(1, 1), (2, 0), (3, 1)] {
            let mut g = main_phase();
            let me = g.attacker;
            g.put_token_stack(me, &GOBLIN, count);
            let cast = cast(&mut g, card);
            let Opt::Cast { slot, .. } = cast else {
                unreachable!("an option to cast");
            };
            let play = if is_land { Opt::PlayLand(slot) } else { cast };
            g.pick(DecisionKind::Priority, play);
            resolve(&mut g, |_, _| None);
            assert_eq!(goblins(&g), left, "{} beside {count}", card.name);
            let entered = g.s.object(slot).zone() == Zone::Battlefield;
            assert_eq!(entered, count > 1, "{} beside {count}", card.name);
        }
    }
}
