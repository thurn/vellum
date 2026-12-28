//! What cumulative upkeep ([`Ability::cumulative_upkeep`]) may cost beside generic mana and life:
//! mana of either of two colors, snow mana, creatures sacrificed and cards discarded, each paid for
//! every age counter at once or not at all (see [CR 702.24a]).
//!
//! [CR 702.24a]: https://yawgatog.com/resources/magic-rules/#R70224a

use vellum_card::prelude::{
    Ability, CardDef, Cost, CostPart, CounterKind, Face, Filter, Governed, ManaColor, ManaSet,
    Objects, PermanentRule, Players, Purpose, RuleChange, Supertypes, TurnStep, Types, When, card,
    gain_life, mana, you,
};

use super::cast::Game;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, Decision, Decklist, Opt, Profile};

const ENCHANTMENT: Face = Face::EMPTY
    .cost(vellum_card::ManaCost::NONE)
    .types(Types::ENCHANTMENT);
const CREATURE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.types(Types::CREATURE).power_toughness(2, 2)
};

/// "Cumulative upkeep {G} or {W}"
static EITHER: CardDef = card(
    "Test Either",
    &[ENCHANTMENT.abilities(&[Ability::cumulative_upkeep(Cost::mana(mana("{G/W}")))])],
);
/// "Cumulative upkeep {S}"
static SNOWY: CardDef = card(
    "Test Snowy",
    &[ENCHANTMENT.abilities(&[Ability::cumulative_upkeep(Cost::mana(mana("{S}")))])],
);
/// "Cumulative upkeep—Sacrifice a creature."
static GORGER: CardDef = card(
    "Test Gorger",
    &[
        CREATURE.abilities(&[Ability::cumulative_upkeep(Cost::of_parts(&[
            CostPart::sacrifice(Filter::Types(Types::CREATURE)),
        ]))]),
    ],
);
/// "Cumulative upkeep—Discard a card."
static SPHINX: CardDef = card(
    "Test Sphinx",
    &[
        CREATURE.abilities(&[Ability::cumulative_upkeep(Cost::of_parts(&[
            CostPart::discard(Filter::Any),
        ]))]),
    ],
);
/// "This enchantment can't have counters put on it." and "Cumulative upkeep {S}"
static BARE: CardDef = card(
    "Test Bare",
    &[ENCHANTMENT.abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{S}"))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::OfPermanents {
                permanents: Objects::This,
                rule: PermanentRule::CantGetAnyCounters,
            },
            when: When::AsUsual,
        }),
    ])],
);
/// "Cumulative upkeep {G} or {W}" twice.
static TWICE: CardDef = card(
    "Test Twice",
    &[ENCHANTMENT.abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{G/W}"))),
        Ability::cumulative_upkeep(Cost::mana(mana("{G/W}"))),
    ])],
);
/// "For each {G} in a cost, you may pay 2 life rather than pay that mana."
static BARGAIN: CardDef = card(
    "Test Bargain",
    &[ENCHANTMENT.abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::LifeForMana(ManaColor::Green),
        when: When::AsUsual,
    })])],
);
/// "{T}: You gain 1 life.", which its controller may do with the trigger on the stack.
static BELL: CardDef = card(
    "Test Bell",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::TAP).effect(&gain_life(you(), 1))])],
);
static BEAR: CardDef = card("Test Bear", &[CREATURE]);
static FOREST: CardDef = card(
    "Test Forest",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])],
);
static PLAINS: CardDef = card(
    "Test Plains",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::White))])],
);
static SNOW: CardDef = card(
    "Test Snow Forest",
    &[Face::EMPTY
        .types(Types::LAND)
        .supertypes(Supertypes::SNOW)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])],
);

static CARDS: CardTable = CardTable::new(&[
    &EITHER, &SNOWY, &GORGER, &SPHINX, &BARE, &TWICE, &BARGAIN, &BELL, &BEAR, &FOREST, &PLAINS,
    &SNOW,
]);
const DECK: &Decklist = &[
    (1, EITHER.name),
    (1, SNOWY.name),
    (1, GORGER.name),
    (1, SPHINX.name),
    (1, BARE.name),
    (1, TWICE.name),
    (1, BARGAIN.name),
    (1, BELL.name),
    (4, BEAR.name),
    (20, FOREST.name),
    (6, PLAINS.name),
    (6, SNOW.name),
];

/// A game in which the starting player controls `card` with `ages` age counters on it.
fn aged(card: &CardDef, ages: u8) -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let slot = g.give(g.me, card.name, Zone::Battlefield);
    if ages > 0 {
        let mut board = g.s.board();
        board.set_counters(slot, CounterKind::Age, ages).unwrap();
    }
    (g, slot)
}

fn lands(g: &mut Game, card: &CardDef, count: usize) -> Vec<Slot> {
    (0..count)
        .map(|_| g.give(g.me, card.name, Zone::Battlefield))
        .collect()
}

fn tapped(g: &Game, lands: &[Slot]) -> usize {
    (lands.iter())
        .filter(|&&land| g.s.object(land).is_tapped())
        .count()
}

/// Passes priority until the starting player's next upkeep is over or asks something that `is` a
/// payment, which it returns.
fn next_payment(g: &mut Game) -> Option<Decision> {
    let turn = g.s.turn().number();
    loop {
        let d = g.decide();
        if matches!(
            d.prompt.purpose,
            Purpose::UnlessPays | Purpose::MaySacrifice | Purpose::MayPay
        ) {
            return Some(d);
        }
        if g.s.turn().number() > turn
            && g.s.turn().active() == g.me
            && g.s.turn().step() > TurnStep::Upkeep
        {
            return None;
        }
        g.choose(Choice(0));
    }
}

fn ages(g: &Game, slot: Slot) -> u8 {
    g.s.counters_of(slot, CounterKind::Age)
}

fn zone(g: &Game, slot: Slot) -> Zone {
    g.s.object(slot).zone()
}

#[test]
fn each_counter_is_paid_with_mana_of_either_color() {
    let (mut g, card) = aged(&EITHER, 1);
    let mut all = lands(&mut g, &FOREST, 1);
    all.extend(lands(&mut g, &PLAINS, 1));
    let d = next_payment(&mut g).unwrap();
    assert_eq!(d.prompt.cost, mana("{G/W}{G/W}"));
    assert_eq!(d.about.sole(), Some(card), "about what the payment keeps");
    g.pick(Opt::Yes);
    assert_eq!((ages(&g, card), tapped(&g, &all)), (2, 2));
    assert_eq!(zone(&g, card), Zone::Battlefield);
}

/// A cost holds seven hybrid symbols of a pair. The ninth and the eighth are asked for as symbols of
/// the colors that the player has.
#[test]
fn more_counters_than_a_cost_holds_hybrid_symbols_are_paid_in_one_question() {
    for (forests, plains) in [(9, 0), (8, 1), (4, 5)] {
        let (mut g, card) = aged(&EITHER, 8);
        let mut all = lands(&mut g, &FOREST, forests);
        all.extend(lands(&mut g, &PLAINS, plains));
        let d = next_payment(&mut g).unwrap();
        assert_eq!(d.prompt.cost.mana_value(), 9);
        g.pick(Opt::Yes);
        assert_eq!((ages(&g, card), tapped(&g, &all)), (9, 9));
        assert_eq!(zone(&g, card), Zone::Battlefield);
    }
    let (mut g, card) = aged(&EITHER, 8);
    lands(&mut g, &FOREST, 8);
    assert!(next_payment(&mut g).is_none());
    assert_eq!(zone(&g, card), Zone::Graveyard);
}

/// A player with no mana pays for nine symbols with 18 life.
#[test]
fn life_pays_for_the_symbols_past_those_a_cost_holds() {
    let (mut g, card) = aged(&EITHER, 8);
    g.give(g.me, BARGAIN.name, Zone::Battlefield);
    g.s.board().set_life(g.me, 40);
    assert_eq!(next_payment(&mut g).unwrap().prompt.cost.mana_value(), 9);
    g.pick(Opt::Yes);
    assert_eq!(g.s.player(g.me).life(), 40 - 18);
    assert_eq!(zone(&g, card), Zone::Battlefield);
}

#[test]
fn a_snow_cost_is_paid_with_mana_of_snow_sources_alone() {
    let (mut g, card) = aged(&SNOWY, 1);
    lands(&mut g, &FOREST, 3);
    lands(&mut g, &SNOW, 1);
    assert!(
        next_payment(&mut g).is_none(),
        "one snow mana for {{S}}{{S}}"
    );
    assert_eq!(zone(&g, card), Zone::Graveyard);

    let (mut g, card) = aged(&SNOWY, 1);
    let forests = lands(&mut g, &FOREST, 3);
    let snow = lands(&mut g, &SNOW, 2);
    let d = next_payment(&mut g).unwrap();
    assert_eq!(d.prompt.cost, mana("{S}{S}"));
    g.pick(Opt::Yes);
    assert_eq!((tapped(&g, &snow), tapped(&g, &forests)), (2, 0));
    assert_eq!(zone(&g, card), Zone::Battlefield);
}

/// More snow mana than a cost can say is more than the player has: nothing is asked.
#[test]
fn a_total_that_no_cost_holds_cant_be_paid() {
    let (mut g, card) = aged(&SNOWY, u8::MAX - 1);
    lands(&mut g, &SNOW, 2);
    assert!(next_payment(&mut g).is_none());
    assert_eq!(zone(&g, card), Zone::Graveyard);
}

#[test]
fn a_creature_is_sacrificed_for_each_counter() {
    let (mut g, gorger) = aged(&GORGER, 1);
    let bears = lands(&mut g, &BEAR, 3);
    let d = next_payment(&mut g).unwrap();
    assert_eq!(
        (d.prompt.purpose, d.prompt.count),
        (Purpose::MaySacrifice, 2)
    );
    assert_eq!(d.about.sole(), Some(gorger));
    g.pick(Opt::Object(bears[0]));
    g.pick(Opt::Object(bears[1]));
    let zones = [gorger, bears[0], bears[1], bears[2]].map(|slot| zone(&g, slot));
    let (stays, dies) = (Zone::Battlefield, Zone::Graveyard);
    assert_eq!(zones, [stays, dies, dies, stays]);
}

#[test]
fn the_permanent_may_pay_for_itself_and_too_few_creatures_pay_nothing() {
    let (mut g, gorger) = aged(&GORGER, 0);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    next_payment(&mut g).unwrap();
    g.pick(Opt::Object(gorger));
    assert_eq!(zone(&g, gorger), Zone::Graveyard);
    assert_eq!(next_payment(&mut g), None);
    assert_eq!(zone(&g, bear), Zone::Battlefield, "sacrificed once");

    let (mut g, gorger) = aged(&GORGER, 2);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    assert_eq!(next_payment(&mut g), None, "two creatures for three");
    assert_eq!(zone(&g, gorger), Zone::Graveyard);
    assert_eq!(zone(&g, bear), Zone::Battlefield);

    let (mut g, gorger) = aged(&GORGER, 0);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    next_payment(&mut g).unwrap();
    g.pick(Opt::Done);
    assert_eq!(zone(&g, gorger), Zone::Graveyard);
    assert_eq!(zone(&g, bear), Zone::Battlefield);
}

#[test]
fn a_card_is_discarded_for_each_counter() {
    let discarded = |g: &Game| g.s.zone(ZoneKey::Of(g.me, Zone::Graveyard)).count();
    let (mut g, sphinx) = aged(&SPHINX, 1);
    for _ in 0..4 {
        g.give(g.me, BEAR.name, Zone::Hand);
    }
    let d = next_payment(&mut g).unwrap();
    assert_eq!((d.prompt.purpose, d.prompt.count), (Purpose::MayPay, 2));
    assert_eq!(d.about.sole(), Some(sphinx));
    g.pick(Opt::Yes);
    g.choose(Choice(0));
    g.choose(Choice(0));
    assert_eq!((discarded(&g), zone(&g, sphinx)), (2, Zone::Battlefield));

    let (mut g, sphinx) = aged(&SPHINX, 40);
    assert_eq!(next_payment(&mut g), None, "fewer cards in hand");
    assert_eq!(zone(&g, sphinx), Zone::Graveyard);
}

/// Nothing is owed for no counters, so the permanent is kept and nobody is asked.
#[test]
fn a_permanent_that_no_counter_can_be_put_on_is_kept() {
    let (mut g, card) = aged(&BARE, 0);
    assert_eq!(next_payment(&mut g), None);
    assert_eq!((ages(&g, card), zone(&g, card)), (0, Zone::Battlefield));
}

/// See CR 702.24b: each ability counts the counters that both put.
#[test]
fn each_of_two_instances_counts_all_the_counters() {
    let (mut g, card) = aged(&TWICE, 0);
    lands(&mut g, &FOREST, 3);
    let d = next_payment(&mut g).unwrap();
    assert_eq!(d.prompt.cost, mana("{G/W}"));
    g.pick(Opt::Yes);
    let d = next_payment(&mut g).unwrap();
    assert_eq!(d.prompt.cost, mana("{G/W}{G/W}"));
    g.pick(Opt::Yes);
    assert_eq!((ages(&g, card), zone(&g, card)), (2, Zone::Battlefield));
}

#[test]
fn a_permanent_that_left_with_the_trigger_on_the_stack_is_not_paid_for() {
    let (mut g, gorger) = aged(&GORGER, 0);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    g.give(g.me, BELL.name, Zone::Battlefield);
    let turn = g.s.turn().number();
    loop {
        g.decide();
        if !g.s.stack().is_empty() {
            break;
        }
        assert!(g.s.turn().number() <= turn + 2, "no trigger");
        g.choose(Choice(0));
    }
    let mut sink = Sink::off();
    (g.s.move_object(&mut sink, gorger, Zone::Hand, Place::Top)).unwrap();
    assert_eq!(next_payment(&mut g), None);
    assert_eq!(zone(&g, bear), Zone::Battlefield);
    assert_ne!(zone(&g, gorger), Zone::Graveyard);
}
