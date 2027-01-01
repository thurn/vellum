//! What one token of a stack takes, deals or is asked about apart from its twins: damage assigned
//! to a stack, poison after prevention, what is noted of each token's damage, a random pick, an
//! entry trigger's amount and a replacement of its own move.

use super::picked::resolve;
use super::*;
use crate::facade::card::{ObjectAbility, Purpose};
use crate::facade::state::{Continuous, CounterKind, Duration, Shield};
use vellum_card::effect::build::target;
use vellum_card::effect::build::{
    choose_at_random, create_tokens, damage_from, deal_damage_to, destroy, if_then, if_you_do,
    may_pay_cost, permanents, sequence, those, with_saved_count,
};
use vellum_card::phrases::assigns_combat_damage;
use vellum_card::{Assigns, LayerSpec, Modification, Objects, TargetSpec};
use vellum_kernel::state::{ShieldFilter, ShieldLimit, ShieldScope};
use vellum_kernel::{Number as _, UnsignedNumber as _};

const CREATURES: Objects = permanents(Filter::Types(Types::CREATURE));

macro_rules! token {
    ($name:expr, $power:expr, $toughness:expr) => {
        CardDef {
            name: $name,
            shape: Shape::Single,
            faces: &[Face {
                types: Types::CREATURE,
                power: Some($power),
                toughness: Some($toughness),
                ..Face::EMPTY
            }],
            tokens: &[],
        }
    };
}

static GUARD: CardDef = token!("Shared Guard", 4, 4);
/// "You may assign this creature's combat damage divided as you choose among defending player
/// and/or any number of creatures defending player controls."
static ORGG: CardDef = vellum_card::card(
    "Shared Orgg",
    &[Face {
        types: Types::CREATURE,
        power: Some(6),
        toughness: Some(20),
        abilities: &[Ability::rule_change(&assigns_combat_damage(
            Objects::This,
            Assigns::DividedAmongDefendingAndCreatures,
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static SCOUT: CardDef = token!("Shared Scout", 1, 1);

static TOXIC: CardDef = vellum_card::card(
    "Shared Toxic",
    &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(3),
        abilities: &[Ability::toxic(1)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Whenever you gain life, this creature deals 1 damage to each opponent."
static PINGER: CardDef = vellum_card::card(
    "Shared Pinger",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::triggered(&Trigger::gains_life(Players::You))
            .effect(&deal_damage_to(Players::EachOpponent, 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Whenever another creature you control enters, you may pay life equal to its power. If you do,
/// put that many +1/+1 counters on it."
static BROKER: CardDef = vellum_card::card(
    "Shared Broker",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(3),
        abilities: &[Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::Another(Filter::Types(Types::CREATURE)),
        ))
        .effect(&with_saved_count(
            &Amount::Power(Objects::TriggeredOn),
            &sequence(&[
                may_pay_cost(
                    you(),
                    Cost::of(
                        vellum_card::mana::mana("{0}"),
                        &[CostPart::LifeFor(&Amount::Carried)],
                    ),
                ),
                if_then(
                    if_you_do(),
                    &Effect::AddCounters {
                        objects: Objects::TriggeredOn,
                        kind: CounterKind::PlusOne,
                        count: Amount::Carried,
                    },
                ),
            ]),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static RECRUIT: CardDef = token!("Shared Recruit", 2, 2);

/// "{0}: You gain 1 life."
///
/// "{0}: Create three 2/2 tokens."
///
/// "{0}: Choose a creature at random. Destroy it."
///
/// "{0}: Destroy all creatures."
static HORN: CardDef = CardDef {
    tokens: &[&RECRUIT],
    ..vellum_card::card(
        "Shared Horn",
        &[Face {
            types: Types::ENCHANTMENT,
            abilities: &[
                Ability::activated(Cost::NONE).effect(&gain_life(you(), 1)),
                Ability::activated(Cost::NONE).effect(&create_tokens(Players::You, &RECRUIT, 3)),
                Ability::activated(Cost::NONE)
                    .effect(&sequence(&[choose_at_random(CREATURES), destroy(those())])),
                Ability::activated(Cost::NONE).effect(&destroy(CREATURES)),
            ],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
    )
};

/// "Whenever a creature dies, you gain 1 life."
///
/// "All creatures have 'If this permanent would be put into a graveyard, you may put it on top of
/// its owner's library instead.'"
static NEST: CardDef = vellum_card::card(
    "Shared Nest",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::of(
                TriggerEvent::Dies,
                Subject::A(Filter::Types(Types::CREATURE)),
            ))
            .effect(&gain_life(you(), 1)),
            Ability::static_ability(&LayerSpec {
                affected: CREATURES,
                condition: None,
                modifications: &[Modification::grant(0)],
            }),
        ])
        .grants(&[Ability::replacing(
            &Replacement::THIS_PUT_INTO_GRAVEYARD_MAY_TOP,
        )])],
);

/// "{0}: Destroy target creature that dealt damage to you this turn." It makes the game keep whom
/// each creature damaged.
static SPEAR: CardDef = vellum_card::card(
    "Shared Spear",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE)
            .target(&TargetSpec::permanent(Filter::DealtDamageToYouThisTurn))
            .effect(&destroy(target()))])],
);

/// "If damage would be dealt to this creature, sacrifice that many permanents instead."
static LICH: CardDef = vellum_card::card(
    "Shared Lich",
    &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(30),
        abilities: &[Ability::replacing(&Replacement::damage_to_this_sacrifices())],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Whenever this creature is dealt damage, you gain 1 life."
static MARTYR: CardDef = vellum_card::card(
    "Shared Martyr",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(9),
        abilities: &[Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "{0}: This creature deals 1 damage to each creature."
static SWEEPER: CardDef = vellum_card::card(
    "Shared Sweeper",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(9),
        abilities: &[Ability::activated(Cost::NONE).effect(&damage_from(
            Objects::This,
            &Recipients::Permanents(CREATURES),
            Amount::Fixed(1),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "If a card or token would be put into a graveyard from anywhere, exile it instead."
static REST: CardDef = vellum_card::card(
    "Shared Rest",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::put_into(
            &Filter::Any,
            vellum_card::Zone::Graveyard,
            vellum_card::Zone::Exile,
        ))])],
);

static CARDS: CardTable = CardTable::new(&[
    &REST, &LAND, &GUARD, &ORGG, &SCOUT, &TOXIC, &PINGER, &BROKER, &HORN, &NEST, &SPEAR, &LICH,
    &MARTYR, &SWEEPER,
]);
const DECK: &Decklist = &[
    (48, LAND.name),
    (1, REST.name),
    (1, LICH.name),
    (1, MARTYR.name),
    (1, SWEEPER.name),
    (1, SPEAR.name),
    (1, GUARD.name),
    (1, ORGG.name),
    (1, SCOUT.name),
    (1, TOXIC.name),
    (1, PINGER.name),
    (1, BROKER.name),
    (1, HORN.name),
    (1, NEST.name),
];

fn main_phase(seed: u64) -> LargeGame {
    let mut g = LargeGame::with(&CARDS, DECK, seed);
    let me = g.attacker;
    let mut board = g.s.board();
    board.set_step(TurnStep::PrecombatMain);
    board.set_priority(me);
    g
}

/// Every token on the battlefield of the card of this name: the slot and how many it holds.
fn slots(g: &LargeGame, card: &CardDef) -> Vec<(LargeSlot, u64)> {
    (g.s.battlefield().iter().copied())
        .filter(|&slot| g.s.definition_name(&g.t, slot) == card.name)
        .map(|slot| (slot, g.s.multiplicity(slot)))
        .collect()
}

fn count(g: &LargeGame, card: &CardDef) -> u64 {
    slots(g, card).iter().map(|&(_, n)| n).sum()
}

fn activate(g: &mut LargeGame, horn: LargeSlot, ability: u16) {
    let ability = ObjectAbility::own(ability.try_into().unwrap());
    let option = Opt::Activate {
        slot: horn,
        ability,
    };
    g.pick(DecisionKind::Priority, option);
}

/// "Lethal damage" is for each token: 6 damage divided onto a stack of 4/4 tokens kills one and
/// marks 2 on a second.
#[test]
fn damage_past_what_kills_whole_tokens_stays_on_another() {
    let mut g = LargeGame::with(&CARDS, DECK, 3);
    let (a, d) = (g.attacker, g.defender());
    let orgg = g.put_token_stack(a, &ORGG, 1);
    g.put_token_stack(d, &GUARD, 3);
    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::attack(orgg));
    g.finish_attackers();
    for _ in 0..200 {
        let Step::Decide(decision) = g.step() else {
            panic!("the game ended");
        };
        if g.s.turn().step() == TurnStep::PostcombatMain {
            break;
        }
        // Lethal damage onto the first creature offered, and the rest onto the next.
        let choice = match decision.kind {
            DecisionKind::DamageDivision => (0..decision.len())
                .map(|i| Choice(i as u16))
                .rfind(|&i| matches!(decision.candidates.option(i), Some(Opt::Number(_))))
                .map_or(Choice(0), |most| {
                    let four = (LargeGame::options(&decision).iter())
                        .position(|&o| o == Opt::Number(4u8.into()));
                    four.map_or(most, Choice::at)
                }),
            _ => Choice(0),
        };
        apply(&mut g.s, &g.t, &mut g.x, &mut Replay, choice);
    }
    assert_eq!(g.s.player(d).life().to_i64(), 20);
    assert_eq!(count(&g, &GUARD), 2);
    let marked: i64 = (slots(&g, &GUARD).iter())
        .map(|&(slot, n)| g.s.object(slot).damage().to_i64() * n as i64)
        .sum();
    assert_eq!(marked, 2);
}

#[test]
fn a_toxic_token_whose_damage_was_all_prevented_gives_no_poison() {
    let mut g = LargeGame::with(&CARDS, DECK, 3);
    let (a, d) = (g.attacker, g.defender());
    let stack = g.put_token_stack(a, &TOXIC, 3);
    let shield = Shield {
        limit: ShieldLimit::Next(3u8.into()),
        scope: ShieldScope::To,
        filter: ShieldFilter::Any,
    };
    let card = g.s.copiable(stack).record(&g.t).0;
    let prevent = Continuous::Prevent(vellum_kernel::state::Subject::Player(d), shield);
    g.s.start_effect(card, prevent, Duration::EndOfTurn)
        .unwrap();
    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::AttackAll(stack));
    g.finish_attackers();
    assert_eq!(g.pass_until_end_of_combat_or_over(), None);
    let poison = g.s.player_counters_of(d, CounterKind::Poison).to_u64();
    assert_eq!((g.s.player(d).life().to_i64(), poison), (14, 2));
}

/// How many tokens of `card`'s have dealt `player` damage this turn, and how much each dealt.
fn dealers(g: &LargeGame, card: &CardDef, player: crate::facade::ids::Seat) -> (u64, Vec<u64>) {
    let mut tokens = 0;
    let mut amounts = Vec::new();
    for (slot, n) in slots(g, card) {
        let source = g.s.object_ref(slot);
        let dealt = g.s.damage_dealt_to(source, player).to_u64();
        if dealt > 0 {
            tokens += n;
            amounts.push(dealt);
        }
    }
    (tokens, amounts)
}

#[test]
fn each_token_that_pings_alone_is_noted_with_its_own_damage() {
    let mut g = main_phase(3);
    let (me, them) = (g.attacker, g.defender());
    let horn = g.put_card(me, HORN.name);
    g.put_token_stack(me, &PINGER, 2);
    activate(&mut g, horn, 0);
    resolve(&mut g, |_, _| None);
    assert_eq!(g.s.player(them).life().to_i64(), 18);
    let (tokens, amounts) = dealers(&g, &PINGER, them);
    assert_eq!(tokens, 2);
    assert!(amounts.iter().all(|&n| n == 1), "{amounts:?}");
}

#[test]
fn of_attackers_with_some_damage_prevented_only_those_that_dealt_are_noted() {
    let mut g = LargeGame::with(&CARDS, DECK, 3);
    let (a, d) = (g.attacker, g.defender());
    let stack = g.put_token_stack(a, &SCOUT, 3);
    let shield = Shield {
        limit: ShieldLimit::Next(1u8.into()),
        scope: ShieldScope::To,
        filter: ShieldFilter::Any,
    };
    let card = g.s.copiable(stack).record(&g.t).0;
    let prevent = Continuous::Prevent(vellum_kernel::state::Subject::Player(d), shield);
    g.s.start_effect(card, prevent, Duration::EndOfTurn)
        .unwrap();
    g.pass_to_attackers();
    g.pick(DecisionKind::Attacker, Opt::AttackAll(stack));
    g.finish_attackers();
    assert_eq!(g.pass_until_end_of_combat_or_over(), None);
    assert_eq!(dealers(&g, &SCOUT, d).0, 2);
}

/// Nine tokens and one other creature are ten creatures.
#[test]
fn a_random_pick_counts_each_token_of_a_stack() {
    let others = (0..40)
        .filter(|&seed| {
            let mut g = main_phase(seed);
            let me = g.attacker;
            let horn = g.put_card(me, HORN.name);
            g.put_token_stack(me, &SCOUT, 9);
            g.put_token_stack(me, &GUARD, 1);
            activate(&mut g, horn, 2);
            resolve(&mut g, |_, _| None);
            count(&g, &GUARD) == 0
        })
        .count();
    assert!((1..12).contains(&others), "{others} of 40");
}

#[test]
fn each_entering_token_of_a_stack_is_paid_for_by_its_own_power() {
    let mut g = main_phase(3);
    let me = g.attacker;
    let horn = g.put_card(me, HORN.name);
    g.put_card(me, BROKER.name);
    activate(&mut g, horn, 1);
    resolve(&mut g, |_, _| None);
    assert_eq!(g.s.player(me).life().to_i64(), 14);
    for (slot, _) in slots(&g, &RECRUIT) {
        let counters = g.s.counters(slot).get(CounterKind::PlusOne).to_u64();
        assert_eq!(counters, 2);
    }
    assert_eq!(count(&g, &RECRUIT), 3);
}

/// Each token's own replacement effect is chosen for separately (see CR 614.1a), also where
/// another effect would exile it.
#[test]
fn some_tokens_of_a_stack_go_on_top_and_the_rest_die() {
    for rest_in_peace in [false, true] {
        let mut g = main_phase(3);
        let me = g.attacker;
        let horn = g.put_card(me, HORN.name);
        g.put_card(me, NEST.name);
        if rest_in_peace {
            g.put_card(me, REST.name);
        }
        g.put_token_stack(me, &SCOUT, 5);
        activate(&mut g, horn, 3);
        let mut asked = false;
        resolve(&mut g, |_, d| {
            let number = matches!(LargeGame::options(d).first(), Some(Opt::Number(_)));
            asked |= number;
            // Two of the five go on top. Any other question takes the first answer.
            number.then_some(Choice(2))
        });
        assert!(asked, "how many go on top");
        assert_eq!(count(&g, &SCOUT), 0);
        let died = if rest_in_peace { 0 } else { 3 };
        assert_eq!(g.s.player(me).life().to_i64(), 20 + died, "{rest_in_peace}");
    }
}

/// The sacrificed permanents leave as the damage of the same time is dealt, so their abilities
/// don't trigger on it, and those of the tokens that stay do. The tokens share one stack, or have a
/// slot each.
#[test]
fn only_the_tokens_that_stay_trigger_on_damage_that_a_sacrifice_joined() {
    for stacks in [&[3][..], &[1, 1]] {
        let mut g = main_phase(3);
        let me = g.attacker;
        g.put_card(me, LICH.name);
        let sweeper = g.put_card(me, SWEEPER.name);
        for &count in stacks {
            g.put_token_stack(me, &MARTYR, count);
        }
        let before = count(&g, &MARTYR);
        activate(&mut g, sweeper, 0);
        resolve(&mut g, |g, d| {
            (d.prompt.purpose == Purpose::Sacrifice).then(|| {
                let martyr = (0..d.len()).map(|i| Choice(i as u16)).find(|&i| {
                    (d.candidates.object(i))
                        .is_some_and(|slot| g.s.definition_name(&g.t, slot) == MARTYR.name)
                });
                martyr.expect("a token to sacrifice")
            })
        });
        let stayed = count(&g, &MARTYR);
        assert_eq!(stayed, before - 1, "{stacks:?}");
        let life = g.s.player(me).life().to_i64();
        assert_eq!(life, 20 + i64::try_from(stayed).unwrap(), "{stacks:?}");
    }
}
