//! Paying to stop a delayed triggered ability before it triggers ([CR 116.2c]), with a test-only
//! sorcery: "This deals 3 damage to target player or planeswalker. It deals an additional 3 damage
//! to that player or planeswalker at the beginning of your next upkeep step unless that player or
//! that planeswalker's controller pays {U} before that step."
//!
//! [CR 116.2c]: https://yawgatog.com/resources/magic-rules/#R1162c

use vellum_card::effect::build::{
    carried_target, deal_damage_to_any_target, delay_with, gain_life, prevent_next_damage,
    sequence, target, you,
};
use vellum_card::{
    Ability, Amount, CardDef, Cost, CostPart, Duration, Effect, Face, ManaColor, ManaCost, ManaSet,
    Players, TargetKind, TargetSpec, Trigger, Types, card,
};

use super::LAND;
use super::cast::{Game, ISLAND, index_of, object_index};
use crate::facade::decision::Decision;
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::profile::Payment;
use crate::facade::state::{CounterKind, TurnStep, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};
use vellum_kernel::PlayerSet;

pub(crate) static FIRE: CardDef = card(
    "Test Fire",
    &[Face::EMPTY
        .cost(ManaCost::generic(0))
        .types(Types::SORCERY)
        .abilities(&[
            Ability::spell()
                .target(&TargetSpec::one(
                    TargetKind::PermanentOrPlayer,
                    Filter::Types(Types::PLANESWALKER),
                ))
                .effect(&sequence(&[
                    deal_damage_to_any_target(3),
                    delay_with(1, target()),
                ])),
            Ability::triggered(
                &Trigger::step(TurnStep::Upkeep, Players::You)
                    .next()
                    .cancelable_by(vellum_card::mana("{U}")),
            )
            .effect(&Effect::DealDamage {
                to: carried_target(),
                amount: Amount::Fixed(3),
            }),
        ])],
);
/// "When target creature dies this turn, you gain 1 life."
static VIGIL: CardDef = card(
    "Test Vigil",
    &[Face::EMPTY
        .cost(ManaCost::generic(0))
        .types(Types::SORCERY)
        .abilities(&[
            Ability::spell()
                .target(&TargetSpec::creature())
                .effect(&delay_with(1, target())),
            Ability::triggered(&Trigger::carried_dies_this_turn()).effect(&gain_life(you(), 1)),
        ])],
);
/// "Split second. You gain 1 life."
static SPLIT: CardDef = card(
    "Test Split",
    &[Face::EMPTY
        .cost(ManaCost::generic(0))
        .types(Types::INSTANT)
        .abilities(&[
            Ability::split_second(),
            Ability::spell().effect(&gain_life(you(), 1)),
        ])],
);
/// A 1/1 with "Sacrifice this creature: Add {U}."
pub(crate) static SPIRIT: CardDef = card(
    "Test Spirit",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::mana(
            Cost::of_parts(&[CostPart::SACRIFICE]),
            ManaSet::one(ManaColor::Blue),
        )])],
);
/// "Until end of turn, you may pay {1} any time you could cast an instant. If you do, prevent the
/// next 1 damage that would be dealt to any target this turn."
static GUARD: CardDef = card(
    "Test Guard",
    &[Face::EMPTY
        .cost(ManaCost::generic(0))
        .types(Types::INSTANT)
        .abilities(&[
            Ability::spell()
                .target(&TargetSpec::any_target())
                .effect(&delay_with(1, target())),
            Ability::triggered(&Trigger::paid_action(
                vellum_card::mana("{1}"),
                Duration::EndOfTurn,
            ))
            .effect(&prevent_next_damage(carried_target(), 1)),
        ])],
);
static WALKER: CardDef = card(
    "Test Walker",
    &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(7),
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &ISLAND, &FIRE, &VIGIL, &SPLIT, &SPIRIT, &GUARD, &WALKER,
]);
const DECK: &Decklist = &[
    (20, "Test Land"),
    (6, "Test Island"),
    (4, "Test Fire"),
    (2, "Test Vigil"),
    (2, "Test Split"),
    (2, "Test Spirit"),
    (2, "Test Walker"),
];

fn game(profile: Profile) -> Game {
    Game::with(&CARDS, DECK, profile)
}

/// `g.me` casts a free spell called `name` from hand at `aim`, and it resolves.
fn casts_at(g: &mut Game, name: &str, aim: impl Fn(&Decision) -> Option<Choice>) {
    let slot = g.give(g.me, name, Zone::Hand);
    let d = g.decide();
    let cast = (0..d.len())
        .map(Choice::at)
        .find(|&c| matches!(d.candidates.option(c), Some(Opt::Cast { slot: s, .. }) if s == slot))
        .expect("the spell is offered");
    g.choose(cast);
    let d = g.current();
    if d.kind == DecisionKind::Target {
        let choice = aim(&d).unwrap_or_else(|| panic!("no such target in {d:?}"));
        g.choose(choice);
    }
    while !g.s.stack().is_empty() {
        g.choose(Choice(0));
    }
}

fn at_player(player: Seat) -> impl Fn(&Decision) -> Option<Choice> {
    move |d| index_of(d, Opt::Player(player))
}

fn at_object(slot: Slot) -> impl Fn(&Decision) -> Option<Choice> {
    move |d| object_index(d, slot).or_else(|| index_of(d, Opt::Object(slot)))
}

/// The payments the open priority decision offers.
fn payments(g: &mut Game) -> Vec<Opt> {
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Priority);
    (0..d.len())
        .filter_map(|i| d.candidates.option(Choice::at(i)))
        .filter(|o| matches!(o, Opt::CancelDelayed(_)))
        .collect()
}

/// Gives `player` priority in the end step of `g.them`, the turn before `g.me`'s upkeep.
fn their_end_step(g: &mut Game, player: Seat) {
    g.at(g.them, TurnStep::End);
    g.s.board().set_priority(player);
}

/// Everyone passes until `g.me`'s draw step.
fn to_my_draw_step(g: &mut Game) {
    for _ in 0..40 {
        if g.s.turn().active() == g.me && g.s.turn().step() == TurnStep::Draw {
            return;
        }
        g.decide();
        g.choose(Choice(0));
    }
    panic!("the draw step never came");
}

fn life(g: &Game, player: Seat) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(player).life())
}

fn loyalty(g: &Game, slot: Slot) -> u64 {
    vellum_kernel::UnsignedNumber::to_u64(g.s.counters(slot).get(CounterKind::Loyalty))
}

#[test]
fn unpaid_the_ability_deals_its_damage_once_and_cannot_be_stopped_after_it_triggers() {
    let mut g = game(Profile::EXACT);
    let them = g.them;
    casts_at(&mut g, "Test Fire", at_player(them));
    assert_eq!(life(&g, them), 17);
    g.give(them, "Test Island", Zone::Battlefield);
    their_end_step(&mut g, them);
    assert_eq!(payments(&mut g).len(), 1);
    // The trigger is put on the stack as the engine goes on to the next priority. An instant in the
    // caster's hand makes that priority a decision.
    g.give(g.me, "Test Split", Zone::Hand);
    g.decide();
    while g.s.stack().is_empty() {
        g.choose(Choice(0));
        g.decide();
    }
    // It has triggered, so the player it is about can no longer pay.
    assert_eq!(g.s.turn().step(), TurnStep::Upkeep);
    g.s.board().set_priority(them);
    assert!(payments(&mut g).is_empty());
    to_my_draw_step(&mut g);
    assert_eq!(life(&g, them), 14);
    assert!(g.s.delayed().is_empty());
}

#[test]
fn paying_stops_the_ability_without_the_stack_and_keeps_priority() {
    let mut g = game(Profile::EXACT);
    let (me, them) = (g.me, g.them);
    casts_at(&mut g, "Test Fire", at_player(them));
    let island = g.give(them, "Test Island", Zone::Battlefield);
    their_end_step(&mut g, me);
    assert!(payments(&mut g).is_empty(), "the caster has nothing to pay");
    their_end_step(&mut g, them);
    let pay = payments(&mut g)[0];
    g.pick(pay);
    assert!(g.s.stack().is_empty());
    assert!(g.s.object(island).is_tapped());
    let d = g.current();
    assert_eq!((d.kind, d.player), (DecisionKind::Priority, them));
    assert!(payments(&mut g).is_empty());
    assert_eq!(g.s.check_invariants(&g.t), Ok(()));
    to_my_draw_step(&mut g);
    assert_eq!(life(&g, them), 17);
}

#[test]
fn a_player_without_blue_mana_is_offered_nothing() {
    let mut g = game(Profile::EXACT);
    let them = g.them;
    casts_at(&mut g, "Test Fire", at_player(them));
    g.give(them, "Test Land", Zone::Battlefield);
    their_end_step(&mut g, them);
    assert!(payments(&mut g).is_empty());
}

#[test]
fn split_second_does_not_stop_the_payment() {
    let mut g = game(Profile::EXACT);
    let them = g.them;
    casts_at(&mut g, "Test Fire", at_player(them));
    g.give(them, "Test Island", Zone::Battlefield);
    let split = g.give(g.me, "Test Split", Zone::Hand);
    let d = g.decide();
    let cast = (0..d.len())
        .map(Choice::at)
        .find(|&c| matches!(d.candidates.option(c), Some(Opt::Cast { slot, .. }) if slot == split));
    g.choose(cast.expect("the instant is offered"));
    g.s.board().set_priority(them);
    let pay = payments(&mut g)[0];
    g.pick(pay);
    assert_eq!(g.s.stack().len(), 1, "the spell still waits to resolve");
    assert_eq!(g.current().player, them);
    assert!(g.s.delayed().is_empty());
}

#[test]
fn a_planeswalkers_controller_may_pay_for_it() {
    for pays in [false, true] {
        let mut g = game(Profile::EXACT);
        let them = g.them;
        let walker = g.give(them, "Test Walker", Zone::Battlefield);
        casts_at(&mut g, "Test Fire", at_object(walker));
        assert_eq!(loyalty(&g, walker), 4);
        g.give(them, "Test Island", Zone::Battlefield);
        their_end_step(&mut g, them);
        let pay = payments(&mut g)[0];
        if pays {
            g.pick(pay);
        }
        to_my_draw_step(&mut g);
        assert_eq!(loyalty(&g, walker), if pays { 4 } else { 1 });
        assert_eq!((life(&g, g.me), life(&g, them)), (20, 20));
    }
}

#[test]
fn a_planeswalker_that_left_is_not_paid_for_and_nobody_is_dealt_damage() {
    let mut g = game(Profile::EXACT);
    let them = g.them;
    let walker = g.give(them, "Test Walker", Zone::Battlefield);
    casts_at(&mut g, "Test Fire", at_object(walker));
    g.give(them, "Test Island", Zone::Battlefield);
    g.s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        walker,
        Zone::Graveyard,
        crate::facade::zone::Place::Top,
    )
    .unwrap();
    their_end_step(&mut g, them);
    assert!(payments(&mut g).is_empty());
    to_my_draw_step(&mut g);
    assert_eq!((life(&g, g.me), life(&g, them)), (20, 20));
}

#[test]
fn a_planeswalker_that_changed_controllers_is_paid_for_by_the_new_one() {
    let mut g = game(Profile::EXACT);
    let (me, them) = (g.me, g.them);
    // Their own planeswalker: the caster is the one who may pay.
    let walker = g.give(me, "Test Walker", Zone::Battlefield);
    casts_at(&mut g, "Test Fire", at_object(walker));
    for player in [me, them] {
        g.give(player, "Test Island", Zone::Battlefield);
    }
    their_end_step(&mut g, them);
    assert!(payments(&mut g).is_empty());
    their_end_step(&mut g, me);
    assert_eq!(payments(&mut g).len(), 1);
}

#[test]
fn two_abilities_each_need_a_payment() {
    let mut g = game(Profile::EXACT);
    let them = g.them;
    casts_at(&mut g, "Test Fire", at_player(them));
    casts_at(&mut g, "Test Fire", at_player(them));
    assert_eq!(life(&g, them), 14);
    g.give(them, "Test Island", Zone::Battlefield);
    their_end_step(&mut g, them);
    let both = payments(&mut g);
    assert_eq!(both.len(), 2);
    g.pick(both[1]);
    assert!(payments(&mut g).is_empty(), "no mana is left for the other");
    to_my_draw_step(&mut g);
    assert_eq!(life(&g, them), 11);
}

#[test]
fn a_creature_sacrificed_for_the_mana_moves_the_ability_that_is_paid_for() {
    for payment in [Payment::Greedy, Payment::Manual] {
        let mut g = game(Profile {
            payment,
            ..Profile::EXACT
        });
        let (me, them) = (g.me, g.them);
        let spirit = g.give(them, "Test Spirit", Zone::Battlefield);
        // The ability that waits for the creature to die is before the one that is stopped.
        casts_at(&mut g, "Test Vigil", at_object(spirit));
        casts_at(&mut g, "Test Fire", at_player(them));
        assert_eq!(g.s.delayed().len(), 2);
        g.at(me, TurnStep::End);
        g.s.board().set_priority(them);
        let pay = payments(&mut g)[0];
        g.pick(pay);
        while g.current().kind != DecisionKind::Priority {
            g.choose(Choice(0));
        }
        assert_eq!(g.s.object(spirit).zone(), Zone::Graveyard);
        assert!(g.s.delayed().is_empty(), "{payment:?}");
        to_my_draw_step(&mut g);
        assert_eq!((life(&g, me), life(&g, them)), (21, 17), "{payment:?}");
    }
}

#[test]
fn the_player_who_can_pay_is_asked_in_the_last_end_step_before_the_upkeep() {
    for island in [false, true] {
        let mut g = game(Profile::SMART);
        let them = g.them;
        casts_at(&mut g, "Test Fire", at_player(them));
        let land = if island { "Test Island" } else { "Test Land" };
        g.give(them, land, Zone::Battlefield);
        g.give(them, "Test Split", Zone::Hand);
        their_end_step(&mut g, them);
        let d = g.decide();
        let asked = g.s.turn().active() == them && g.s.turn().step() == TurnStep::End;
        assert_eq!(asked && d.player == them, island, "{d:?}");
    }
}

/// A game with Test Guards. The decks of the other tests have none.
fn guard_game() -> Game {
    let deck: &Decklist = &[
        (20, "Test Land"),
        (6, "Test Island"),
        (4, "Test Fire"),
        (4, "Test Guard"),
        (4, "Test Walker"),
    ];
    Game::with(&CARDS, deck, Profile::EXACT)
}

/// Moves `slot` from the battlefield to its owner's graveyard.
fn dies(g: &mut Game, slot: Slot) {
    g.s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        slot,
        Zone::Graveyard,
        crate::facade::zone::Place::Top,
    )
    .unwrap();
}

#[test]
fn a_paid_action_is_carried_out_off_the_stack_each_time_it_is_paid_for() {
    let mut g = guard_game();
    let (me, them) = (g.me, g.them);
    for _ in 0..2 {
        g.give(me, "Test Island", Zone::Battlefield);
    }
    casts_at(&mut g, "Test Guard", at_player(them));
    for left in [1, 0] {
        let pay = payments(&mut g)[0];
        g.pick(pay);
        assert!(g.s.stack().is_empty(), "CR 116.1: it doesn't use the stack");
        assert_eq!(g.current().player, me, "the payer keeps priority");
        assert_eq!(g.s.delayed().len(), 1, "it can be paid for again");
        assert_eq!(payments(&mut g).len(), left);
    }
    assert_eq!(g.s.check_invariants(&g.t), Ok(()));
    casts_at(&mut g, "Test Fire", at_player(them));
    assert_eq!((life(&g, me), life(&g, them)), (20, 19));
}

#[test]
fn a_paid_action_protects_the_permanent_the_spell_targeted() {
    let mut g = guard_game();
    let (me, them) = (g.me, g.them);
    let walker = g.give(them, "Test Walker", Zone::Battlefield);
    let other = g.give(them, "Test Walker", Zone::Battlefield);
    g.give(me, "Test Island", Zone::Battlefield);
    casts_at(&mut g, "Test Guard", at_object(walker));
    let pay = payments(&mut g)[0];
    g.pick(pay);
    casts_at(&mut g, "Test Fire", at_object(walker));
    casts_at(&mut g, "Test Fire", at_object(other));
    assert_eq!((loyalty(&g, walker), loyalty(&g, other)), (5, 4));
}

#[test]
fn only_the_spells_controller_may_take_its_paid_action() {
    let mut g = guard_game();
    let (me, them) = (g.me, g.them);
    for player in [me, them] {
        g.give(player, "Test Island", Zone::Battlefield);
    }
    casts_at(&mut g, "Test Guard", at_player(them));
    assert_eq!(payments(&mut g).len(), 1);
    g.s.board().set_priority(them);
    assert!(payments(&mut g).is_empty());
}

#[test]
fn a_paid_action_is_not_offered_without_mana_or_for_a_permanent_that_left() {
    let mut g = guard_game();
    let (me, them) = (g.me, g.them);
    let walker = g.give(them, "Test Walker", Zone::Battlefield);
    casts_at(&mut g, "Test Guard", at_object(walker));
    assert!(payments(&mut g).is_empty(), "there is no mana for it");
    g.give(me, "Test Island", Zone::Battlefield);
    assert_eq!(payments(&mut g).len(), 1);
    dies(&mut g, walker);
    assert!(payments(&mut g).is_empty(), "there is nothing to protect");
}

#[test]
fn a_paid_action_ends_with_the_turn_and_stops_nobody_on_the_way() {
    let mut g = guard_game();
    let (me, them) = (g.me, g.them);
    g.s.set_profile(Profile {
        quiet_pointless: PlayerSet::only(me),
        ..Profile::EXACT
    });
    g.give(me, "Test Island", Zone::Battlefield);
    casts_at(&mut g, "Test Guard", at_player(me));
    assert_eq!(payments(&mut g).len(), 1);
    // A land in the other player's hand makes their main phase the next decision there is.
    g.give(them, "Test Land", Zone::Hand);
    // Whatever they do with the rest of their turn, only the action is there to be paid for.
    let d = g.decide();
    assert_eq!(
        g.s.turn().active(),
        them,
        "asked for the action alone: {d:?}"
    );
    assert!(g.s.delayed().is_empty());
    g.s.board().set_priority(me);
    assert!(payments(&mut g).is_empty());
}

#[test]
fn a_paid_action_is_a_reason_to_stop_while_damage_is_on_the_stack() {
    let mut g = guard_game();
    let (me, them) = (g.me, g.them);
    g.s.set_profile(Profile {
        quiet_pointless: PlayerSet::only(me),
        ..Profile::EXACT
    });
    g.give(me, "Test Island", Zone::Battlefield);
    let walker = g.give(me, "Test Walker", Zone::Battlefield);
    let safe = g.give(them, "Test Walker", Zone::Battlefield);
    casts_at(&mut g, "Test Guard", at_object(walker));
    // The second sorcery keeps the main phase open once the first has resolved. They are one cast to
    // choose, as two copies of a card are.
    for _ in 0..2 {
        g.give(me, "Test Fire", Zone::Hand);
    }
    for (aim, asked) in [(safe, false), (walker, true)] {
        let d = g.decide();
        let cast = (0..d.len())
            .map(Choice::at)
            .find(|&c| matches!(d.candidates.option(c), Some(Opt::Cast { .. })));
        g.choose(cast.expect("the sorcery is offered"));
        let d = g.current();
        g.choose(at_object(aim)(&d).expect("a legal target"));
        g.decide();
        assert_eq!(!g.s.stack().is_empty(), asked);
    }
    assert_eq!(payments(&mut g).len(), 1);
}
