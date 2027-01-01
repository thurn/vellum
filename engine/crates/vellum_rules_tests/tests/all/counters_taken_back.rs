//! "Distribute three -1/-1 counters among one, two, or three target creatures. For each -1/-1
//! counter you put on a creature this way, remove a -1/-1 counter from that creature at the
//! beginning of the next end step." ([`KeywordEffect::DelayForCountersPut`]), on test-only cards
//! ([CR 603.7]).
//!
//! [CR 603.7]: https://yawgatog.com/resources/magic-rules/#R6037

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::{TurnStep as Step, Zone as In};
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const MINUS: CounterKind = CounterKind::MinusOne;

static TAKE_BACK: Effect = Effect::Counters(CounterEffect::RemoveCounters {
    objects: carried_object(),
    kind: Some(MINUS),
    count: Amount::Carried,
    up_to: false,
});

static SWARM: CardDef = card(
    "Test Swarm",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[
            Ability::spell()
                .target(&TargetSpec::creature().range(1, 3))
                .effect(&sequence(&[
                    distribute_counters(MINUS, 3),
                    Effect::Keyword(&KeywordEffect::DelayForCountersPut(1)),
                ])),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
                .effect(&TAKE_BACK),
        ])],
);

static GIANT: CardDef = card(
    "Test Giant",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(9, 9)],
);

const fn enchantment(ability: &'static [Ability]) -> Face {
    Face::EMPTY.types(Types::ENCHANTMENT).abilities(ability)
}

/// "If one or more -1/-1 counters would be put on a creature you control, that many plus one
/// -1/-1 counters are put on it instead."
static BLIGHT: CardDef = card(
    "Test Blight",
    &[enchantment(&[Ability::replacing(
        &Replacement::counters_put(
            &creature_you_control(),
            Some(MINUS),
            false,
            Rewrite::Plus(1),
        ),
    )])],
);

/// "Creatures can't have -1/-1 counters put on them."
static BAR: CardDef = card(
    "Test Bar",
    &[enchantment(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::OfPermanents {
            permanents: permanents(creature()),
            rule: PermanentRule::CantGetCounters(MINUS),
        },
        when: When::AsUsual,
    })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &SWARM, &GIANT, &BLIGHT, &BAR]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (3, SWARM.name),
    (6, GIANT.name),
    (2, BLIGHT.name),
    (2, BAR.name),
];

/// A game with two creatures of the active player's and one of the opponent's.
fn game() -> (Game, [Slot; 3]) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let giants = [me, me, them].map(|player| g.give(player, GIANT.name, In::Battlefield));
    (g, giants)
}

/// The active player casts the Swarm at `aims`, two counters on the first and the rest one each
/// where there are fewer than three, and it resolves.
fn swarm(g: &mut Game, aims: &[Slot]) {
    let me = g.me;
    let spell = g.give(me, SWARM.name, In::Hand);
    g.pick(cast(spell));
    let mut left = aims.iter();
    while g.current().kind != DecisionKind::Priority {
        let d = g.current();
        match d.kind {
            DecisionKind::TargetCount => g.pick(Opt::Number(u8::try_from(aims.len()).unwrap())),
            DecisionKind::Target => g.pick_object(*left.next().expect("a target left")),
            // The shares: the largest first.
            _ => g.choose(Choice::at(d.len() - 1)),
        }
    }
    g.pass_both();
}

/// Passes until the stack is empty in the end step after its triggers.
fn through_the_end_step(g: &mut Game) {
    let me = g.me;
    g.at(me, Step::PostcombatMain);
    // Several of its triggers are put in an order before they go on the stack.
    while g.s.turn().step() != Step::End
        || g.current().kind != DecisionKind::Priority
        || !g.s.stack().is_empty()
    {
        g.choose(Choice(0));
        assert_eq!(g.s.turn().active(), me);
    }
}

fn counters(g: &Game, slots: &[Slot]) -> Vec<u8> {
    slots
        .iter()
        .map(|&slot| g.s.counters_of(slot, MINUS))
        .collect()
}

#[test]
fn each_creature_loses_as_many_as_it_got() {
    let (mut g, giants) = game();
    swarm(&mut g, &[giants[0], giants[2]]);
    let put = counters(&g, &giants);
    assert_eq!(put.iter().sum::<u8>(), 3, "{put:?}");
    assert_eq!(put[1], 0);
    assert_eq!(g.s.delayed().len(), 2, "one for each creature that got any");
    through_the_end_step(&mut g);
    assert_eq!(counters(&g, &giants), [0, 0, 0]);
    assert!(g.s.delayed().is_empty());
}

#[test]
fn counters_that_were_there_before_stay() {
    let (mut g, giants) = game();
    g.s.board().set_counters(giants[0], MINUS, 2).unwrap();
    swarm(&mut g, &giants[..1]);
    assert_eq!(counters(&g, &giants), [5, 0, 0]);
    through_the_end_step(&mut g);
    assert_eq!(counters(&g, &giants), [2, 0, 0]);
}

/// The number is that of the counters really put, not the share announced.
#[test]
fn a_counter_added_by_a_replacement_effect_is_taken_back_too() {
    let (mut g, giants) = game();
    let me = g.me;
    g.give(me, BLIGHT.name, In::Battlefield);
    swarm(&mut g, &giants);
    assert_eq!(counters(&g, &giants), [2, 2, 1]);
    through_the_end_step(&mut g);
    assert_eq!(counters(&g, &giants), [0, 0, 0]);
}

#[test]
fn a_creature_that_got_none_loses_none() {
    let (mut g, giants) = game();
    let me = g.me;
    g.give(me, BAR.name, In::Battlefield);
    g.s.board().set_counters(giants[0], MINUS, 1).unwrap();
    swarm(&mut g, &giants);
    assert!(g.s.delayed().is_empty());
    through_the_end_step(&mut g);
    assert_eq!(counters(&g, &giants), [1, 0, 0]);
}

/// A creature that left and came back is a new object (see CR 400.7), which keeps its counters.
#[test]
fn a_creature_that_left_and_came_back_keeps_its_counters() {
    let (mut g, giants) = game();
    swarm(&mut g, &giants[..1]);
    for zone in [In::Exile, In::Battlefield] {
        (g.s.move_object(&mut Sink::off(), giants[0], zone, Place::Top)).unwrap();
    }
    g.s.board().set_counters(giants[0], MINUS, 1).unwrap();
    through_the_end_step(&mut g);
    assert_eq!(counters(&g, &giants[..1]), [1]);
}

/// The second spell makes abilities for its own counters alone.
#[test]
fn two_of_them_take_back_their_own_counters() {
    let (mut g, giants) = game();
    swarm(&mut g, &giants[..1]);
    swarm(&mut g, &giants);
    assert_eq!(counters(&g, &giants), [4, 1, 1]);
    assert_eq!(g.s.delayed().len(), 4);
    through_the_end_step(&mut g);
    assert_eq!(counters(&g, &giants), [0, 0, 0]);
}
