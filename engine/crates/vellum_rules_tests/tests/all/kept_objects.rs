//! What a resolution remembers: "the amount of {E} paid this way" (see CR 107.14), "creatures
//! tapped this way" (see CR 701.26a) and "those cards" of a mill (see CR 701.17c), each read
//! after other instructions.

use vellum_card::effect::build::{
    add_counters, cards_in, creature, exile, for_each_player, gain_life, hand_of, if_then, may,
    may_pay_any_counters, mill, permanents, return_to_hand, sequence, those, you,
};
use vellum_card::{
    Ability, Amount, CardDef, Condition, Effect, Face, Filter, Objects, PaidAmount, PickLimit,
    Players, Prompt, Purpose, Types, Zone as CardZone,
};

use super::LAND;
use super::cast::{BEAR, Game, cast};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::{CounterKind, Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, Decision, DecisionKind, Decklist, Opt, Profile};

/// An instant with no cost that does `effects`.
macro_rules! instant {
    ($name:expr, $effects:expr $(,)?) => {{
        const EFFECT: Effect = sequence($effects);
        vellum_card::definition::card(
            $name,
            &[Face {
                types: Types::INSTANT,
                abilities: &[Ability::spell().effect(&EFFECT)],
                has_mana_cost: true,
                ..Face::EMPTY
            }],
        )
    }};
}

/// "You may pay any amount of {E}. You gain 1 life. Draw cards equal to the amount of {E} paid
/// this way."
static PAYING: CardDef = instant!(
    "Test Paying",
    &[
        may_pay_any_counters(you(), CounterKind::Energy),
        gain_life(you(), 1),
        Effect::Draw {
            player: Players::You,
            count: Amount::Paid(PaidAmount::CountersPaid),
        },
    ],
);

/// "Tap all creatures. Put a stun counter on each creature tapped this way."
static TAPPING: CardDef = instant!(
    "Test Tapping",
    &[
        Effect::Tap(permanents(creature())),
        add_counters(Objects::Tapped, CounterKind::Stun, 1),
    ],
);

/// "Tap all creatures. You may pay any amount of {E}. If you do, choose up to that many creatures
/// tapped this way. Put a stun counter on each of them."
static STUNNING: CardDef = instant!(
    "Test Stunning",
    &[
        Effect::Tap(permanents(creature())),
        may_pay_any_counters(you(), CounterKind::Energy),
        if_then(
            Condition::Did,
            &sequence(&[
                Effect::ChooseCards {
                    player: you(),
                    among: Objects::Tapped,
                    count: Amount::Paid(PaidAmount::CountersPaid),
                    limit: PickLimit::UpTo,
                    prompt: Prompt::new(Purpose::Choose),
                },
                add_counters(those(), CounterKind::Stun, 1),
            ]),
        ),
    ],
);

/// "Mill three cards. Exile all creature cards from your graveyard. Return those cards to your
/// hand."
static MILLING: CardDef = instant!(
    "Test Milling",
    &[
        mill(you(), 3),
        exile(cards_in(
            CardZone::Graveyard,
            &Players::You,
            Filter::Types(Types::CREATURE)
        )),
        return_to_hand(Objects::Milled),
    ],
);

/// "Each player may exile their hand and draw a card."
static RENEWING: CardDef = instant!(
    "Test Renewing",
    &[for_each_player(
        Players::EachPlayer,
        &may(
            Players::ThatPlayer,
            &sequence(&[
                exile(hand_of(&Players::ThatPlayer)),
                Effect::Draw {
                    player: Players::ThatPlayer,
                    count: Amount::Fixed(1),
                },
            ]),
        ),
    )],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &BEAR, &PAYING, &TAPPING, &STUNNING, &MILLING, &RENEWING,
]);

const DECK: &Decklist = &[
    (24, LAND.name),
    (4, BEAR.name),
    (2, PAYING.name),
    (2, TAPPING.name),
    (2, MILLING.name),
    (2, STUNNING.name),
    (2, RENEWING.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Casts `name` from `me`'s hand and passes until it has resolved or asks something.
fn cast_and_pass(g: &mut Game, name: &str) {
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
    pass(g);
}

fn pass(g: &mut Game) {
    while !g.s.stack().is_empty() {
        let d: Decision = g.current();
        if d.kind != DecisionKind::Priority {
            return;
        }
        g.choose(Choice(0));
    }
}

fn count(g: &Game, zone: Zone) -> u32 {
    g.s.zone(ZoneKey::Of(g.me, zone)).count()
}

/// Leaves `me`'s library holding only one card of each of `names`, and the milling instant that the
/// test then casts.
fn library_of(g: &mut Game, names: &[&str]) -> Vec<Slot> {
    let instant = g.give(g.me, MILLING.name, Zone::Exile);
    let kept: Vec<Slot> = (names.iter())
        .map(|name| g.give(g.me, name, Zone::Exile))
        .collect();
    let rest: Vec<Slot> = g.s.library(g.me).to_vec();
    for slot in rest {
        g.s.move_object(&mut Sink::off(), slot, Zone::Exile, Place::Top)
            .unwrap();
    }
    for &slot in kept.iter().chain([&instant]) {
        g.s.move_object(&mut Sink::off(), slot, Zone::Library, Place::Top)
            .unwrap();
    }
    kept
}

#[test]
fn the_amount_paid_is_read_after_another_instruction() {
    let mut g = game();
    g.s.add_player_counters(g.me, CounterKind::Energy, 3)
        .unwrap();
    cast_and_pass(&mut g, PAYING.name);
    g.pick(Opt::Number(2));
    pass(&mut g);
    assert_eq!(count(&g, Zone::Hand), 2);
    assert_eq!(g.s.player_counters_of(g.me, CounterKind::Energy), 1);
}

#[test]
fn the_amount_paid_is_zero_when_the_player_pays_nothing() {
    let mut g = game();
    g.s.add_player_counters(g.me, CounterKind::Energy, 3)
        .unwrap();
    cast_and_pass(&mut g, PAYING.name);
    g.pick(Opt::Number(0));
    pass(&mut g);
    assert_eq!(count(&g, Zone::Hand), 0);
    assert_eq!(g.s.player_counters_of(g.me, CounterKind::Energy), 3);
}

#[test]
fn a_creature_tapped_already_was_not_tapped_this_way() {
    let mut g = game();
    let tapped = g.give(g.them, BEAR.name, Zone::Battlefield);
    g.s.board().set_tapped(tapped, true);
    let untapped = g.give(g.them, BEAR.name, Zone::Battlefield);
    cast_and_pass(&mut g, TAPPING.name);
    assert!(g.s.stack().is_empty());
    let stun = |slot| vellum_kernel::Number::to_i64(g.s.counters_of(slot, CounterKind::Stun));
    assert_eq!((stun(untapped), stun(tapped)), (1, 0));
}

#[test]
fn a_library_of_two_cards_mills_both_and_both_are_those_cards() {
    let mut g = game();
    library_of(&mut g, &[LAND.name, LAND.name]);
    cast_and_pass(&mut g, MILLING.name);
    assert!(g.s.stack().is_empty());
    assert_eq!(count(&g, Zone::Hand), 2);
}

#[test]
fn a_milled_card_that_left_is_not_among_those_cards() {
    let mut g = game();
    let kept = library_of(&mut g, &[BEAR.name, LAND.name, LAND.name]);
    cast_and_pass(&mut g, MILLING.name);
    assert!(g.s.stack().is_empty());
    assert_eq!(g.s.object(kept[0]).zone(), Zone::Exile);
    assert_eq!(count(&g, Zone::Hand), 2);
}

/// Both players say whether they will before the first exiles anything (see CR 101.4), so the
/// second doesn't see the first player's cards.
#[test]
fn every_player_answers_before_any_of_them_acts() {
    let mut g = game();
    let mine = g.give(g.me, LAND.name, Zone::Hand);
    let theirs = g.give(g.them, LAND.name, Zone::Hand);
    cast_and_pass(&mut g, RENEWING.name);
    assert_eq!(g.current().player, g.me);
    g.pick(Opt::Yes);
    assert_eq!(g.current().player, g.them);
    assert_eq!(g.s.object(mine).zone(), Zone::Hand);
    g.pick(Opt::No);
    assert_eq!(g.s.object(mine).zone(), Zone::Exile);
    assert_eq!(g.s.object(theirs).zone(), Zone::Hand);
    assert_eq!(count(&g, Zone::Hand), 1);
}

#[test]
fn as_many_creatures_as_energy_paid_are_chosen_among_those_tapped() {
    let mut g = game();
    g.s.add_player_counters(g.me, CounterKind::Energy, 1)
        .unwrap();
    let first = g.give(g.them, BEAR.name, Zone::Battlefield);
    let second = g.give(g.them, BEAR.name, Zone::Battlefield);
    cast_and_pass(&mut g, STUNNING.name);
    g.pick(Opt::Number(1));
    g.pick(Opt::Object(first));
    pass(&mut g);
    assert!(g.s.stack().is_empty());
    let stun = |slot| vellum_kernel::Number::to_i64(g.s.counters_of(slot, CounterKind::Stun));
    assert_eq!((stun(first), stun(second)), (1, 0));
}
