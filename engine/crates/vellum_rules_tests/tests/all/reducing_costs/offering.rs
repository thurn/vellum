//! Offering ([CR 702.48a]), the keyword of `CastingOption::Reduced` whose sacrifice is an
//! additional cost: when the spell may be cast, how the sacrificed permanent's mana cost reduces
//! it, and when the permanent is sacrificed.
//!
//! [CR 702.48a]: https://yawgatog.com/resources/magic-rules/#R70248a

use vellum_card::SpellCost;
use vellum_card::prelude::*;

use super::super::cast::{Game, ISLAND, cast, index_of, object_index};
use super::super::stacks::{large_game_of, put_token_stack_on_battlefield, refresh_and_decide};
use crate::facade::card::Purpose;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::{Pending, TurnStep, Zone};
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Opt, Payment, Profile, Replay, Scratch, apply,
};

const GOBLIN: Filter = Filter::Subtype(Subtype::Goblin);

const fn creature(cost: ManaCost) -> Face {
    Face::EMPTY
        .cost(cost)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
}

const fn goblin(cost: ManaCost) -> Face {
    creature(cost).subtypes(Subtypes::of(&[Subtype::Goblin]))
}

/// {4}{U}{U}. Goblin offering.
static PATRON: CardDef = card(
    "Test Patron",
    &[creature(mana("{4}{U}{U}"))
        .casting(&[CastingOption::offering(&[CostPart::sacrifice(GOBLIN)])])],
);
/// {4}{U}. Emerge {3}{U}, sacrificing a creature.
static EMERGER: CardDef = card(
    "Test Emerger",
    &[creature(mana("{4}{U}")).casting(&[CastingOption::emerge(
        mana("{3}{U}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    )])],
);
static BLUE_GOBLIN: CardDef = card("Test Blue Goblin", &[goblin(mana("{1}{U}"))]);
static RED_GOBLIN: CardDef = card("Test Red Goblin", &[goblin(mana("{R}{R}"))]);
static HYBRID_GOBLIN: CardDef = card("Test Hybrid Goblin", &[goblin(mana("{1}{U/R}"))]);
static HUGE_GOBLIN: CardDef = card("Test Huge Goblin", &[goblin(mana("{2}{U}{U}{U}{U}{U}"))]);
/// {1}{U} Goblin. "{T}: Add {U}."
static MANA_GOBLIN: CardDef = card(
    "Test Mana Goblin",
    &[goblin(mana("{1}{U}")).abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue))])],
);
/// A Goblin with no mana cost, as a Goblin token is.
static FREE_GOBLIN: CardDef = card(
    "Test Goblin Token",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .subtypes(Subtypes::of(&[Subtype::Goblin]))
        .power_toughness(1, 1)],
);
static BEAR: CardDef = card("Test Bear", &[creature(mana("{1}{U}"))]);
/// {4}{U}{U}. Goblin offering. Madness {3}{U}.
static MAD_PATRON: CardDef = card(
    "Test Mad Patron",
    &[creature(mana("{4}{U}{U}"))
        .casting(&[
            CastingOption::offering(&[CostPart::sacrifice(GOBLIN)]),
            CastingOption::Madness(mana("{3}{U}")),
        ])
        .abilities(&[Ability::madness()])],
);
/// {0} Instant: "Discard a card."
static DISCARD: CardDef = card(
    "Test Discard",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&discard(you(), 1))])],
);
/// "Spells cost {2} more to cast."
static TAX: CardDef = card(
    "Test Tax",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
            Players::EachPlayer,
            Filter::Any,
            SpellCost::More(2),
        ))])],
);
/// "Each creature spell you cast has emerge. The emerge cost is equal to its mana cost."
static GIVER: CardDef = card(
    "Test Giver",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange::spells_have_emerge(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))])],
);

static CARDS: CardTable = CardTable::new(&[
    &ISLAND,
    &PATRON,
    &EMERGER,
    &BLUE_GOBLIN,
    &RED_GOBLIN,
    &HYBRID_GOBLIN,
    &HUGE_GOBLIN,
    &MANA_GOBLIN,
    &FREE_GOBLIN,
    &BEAR,
    &TAX,
    &MAD_PATRON,
    &DISCARD,
    &GIVER,
]);

const DECK: &Decklist = &[
    (20, "Test Island"),
    (4, "Test Patron"),
    (4, "Test Emerger"),
    (4, "Test Blue Goblin"),
    (4, "Test Red Goblin"),
    (4, "Test Hybrid Goblin"),
    (4, "Test Huge Goblin"),
    (4, "Test Mana Goblin"),
    (4, "Test Goblin Token"),
    (4, "Test Bear"),
    (2, "Test Tax"),
    (2, "Test Mad Patron"),
    (2, "Test Discard"),
    (2, "Test Giver"),
];

const OFFERED: Castings = Castings::only(0);
/// The patron's offering and the emerge that the giver gives it.
const BOTH: Castings = OFFERED.with_emerge();

fn game(payment: Payment) -> Game {
    Game::with(
        &CARDS,
        DECK,
        Profile {
            payment,
            ..Profile::EXACT
        },
    )
}

fn offering(slot: Slot) -> Opt {
    paying(slot, OFFERED)
}

fn paying(slot: Slot, costs: Castings) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    }
}

fn islands(g: &mut Game, n: usize) -> Vec<Slot> {
    (0..n)
        .map(|_| g.give(g.me, ISLAND.name, Zone::Battlefield))
        .collect()
}

fn tapped(g: &Game, lands: &[Slot]) -> usize {
    lands
        .iter()
        .filter(|&&land| g.s.object(land).is_tapped())
        .count()
}

/// Whether the patron can be cast with offering, with `lands` islands and the permanents `with`.
fn offered(lands: usize, with: &[&str]) -> bool {
    let mut g = game(Payment::KeepMostPayable);
    islands(&mut g, lands);
    for name in with {
        g.give(g.me, name, Zone::Battlefield);
    }
    let patron = g.give(g.me, PATRON.name, Zone::Hand);
    index_of(&g.current(), offering(patron)).is_some()
}

/// The fewest islands that pay for the patron with offering, given the permanents `with`.
fn least_islands(with: &[&str]) -> usize {
    (0..=10)
        .find(|&lands| offered(lands, with))
        .expect("payable with ten islands")
}

/// See CR 702.48a: only a spell whose offering cost is paid may be cast as an instant could be.
#[test]
fn only_a_spell_that_is_offered_a_permanent_is_cast_as_an_instant() {
    let mut g = game(Payment::KeepMostPayable);
    islands(&mut g, 8);
    let patron = g.give(g.me, PATRON.name, Zone::Hand);
    let ways = |g: &mut Game| {
        let d = g.current();
        [cast(patron), offering(patron)].map(|opt| index_of(&d, opt).is_some())
    };
    assert_eq!(ways(&mut g), [true, false], "nothing to sacrifice");
    g.at(g.me, TurnStep::Upkeep);
    assert_eq!(ways(&mut g), [false, false]);

    let goblin = g.give(g.me, BLUE_GOBLIN.name, Zone::Battlefield);
    assert_eq!(ways(&mut g), [false, true]);
    g.main(g.me);
    assert_eq!(ways(&mut g), [true, true], "a main phase allows either");

    // The other player's turn, with the priority that player passed.
    g.at(g.them, TurnStep::End);
    g.s.board().set_priority(g.me);
    assert_eq!(ways(&mut g), [false, true]);
    g.pick(offering(patron));
    assert_eq!(g.s.object(goblin).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(patron).zone(), Zone::Stack);
}

/// See CR 702.48a: "you may sacrifice a [quality] permanent", which must be the caster's own.
#[test]
fn only_a_permanent_of_the_quality_that_its_caster_controls_is_offered() {
    assert!(!offered(8, &[BEAR.name]));
    let mut g = game(Payment::KeepMostPayable);
    islands(&mut g, 8);
    g.give(g.them, BLUE_GOBLIN.name, Zone::Battlefield);
    let patron = g.give(g.me, PATRON.name, Zone::Hand);
    assert!(index_of(&g.current(), offering(patron)).is_none());
}

/// See CR 702.48c. Every land here is an Island, so a cost with no red symbol is payable.
#[test]
fn each_symbol_of_the_sacrificed_permanents_mana_cost_reduces_the_spells_cost() {
    // {4}{U}{U} less {1}{U} is {3}{U}.
    assert_eq!(least_islands(&[BLUE_GOBLIN.name]), 4);
    // Red mana that the cost lacks reduces generic mana: {2}{U}{U}.
    assert_eq!(least_islands(&[RED_GOBLIN.name]), 4);
    assert_eq!(least_islands(&[HYBRID_GOBLIN.name]), 4);
    // Three more {U} than the cost has, and {2}, are more than {4}.
    assert_eq!(least_islands(&[HUGE_GOBLIN.name]), 0);
    // No mana cost reduces nothing.
    assert_eq!(least_islands(&[FREE_GOBLIN.name]), 6);
    // A tax is added before the reduction (see CR 601.2f): {2}{4}{U}{U} less {R}{R}.
    assert_eq!(least_islands(&[TAX.name, RED_GOBLIN.name]), 6);
    assert_eq!(least_islands(&[TAX.name, HUGE_GOBLIN.name]), 1);
}

/// See CR 702.48c: "Colored and colorless mana in the sacrificed permanent’s mana cost reduces mana
/// of the same type in spell’s total cost, and any excess reduces that much generic mana".
#[test]
fn a_symbol_of_the_same_color_leaves_generic_mana_as_it_was() {
    let mut g = game(Payment::Manual);
    islands(&mut g, 6);
    g.give(g.me, BLUE_GOBLIN.name, Zone::Battlefield);
    let red = g.give(g.me, RED_GOBLIN.name, Zone::Battlefield);
    let hybrid = g.give(g.me, HYBRID_GOBLIN.name, Zone::Battlefield);
    let patron = g.give(g.me, PATRON.name, Zone::Hand);
    let start = g.s;
    for (chosen, left) in [(red, mana("{2}{U}{U}")), (hybrid, mana("{3}{U}"))] {
        g.s = start;
        g.pick(offering(patron));
        // Applied alone, since the like islands leave one way to pay, which would be paid at once.
        let d = g.decide();
        let at = object_index(&d, chosen).expect("a goblin to sacrifice");
        apply(&mut g.s, &g.t, &mut g.x, &mut Replay, at);
        let cost = crate::facade::cost_being_cast(&g.s, &g.t, 0).expect("a spell being cast");
        assert_eq!(cost.generic, left.generic);
        assert_eq!(cost.symbols, left.symbols);
    }
}

/// See CR 702.48b: the permanent is chosen before mana is paid and sacrificed with the total
/// cost, so it can still tap for mana.
#[test]
fn the_permanent_taps_for_mana_before_it_is_sacrificed() {
    let mut g = game(Payment::Manual);
    let lands = islands(&mut g, 3);
    let goblin = g.give(g.me, MANA_GOBLIN.name, Zone::Battlefield);
    let patron = g.give(g.me, PATRON.name, Zone::Hand);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    g.pick(offering(patron));
    if g.s.object(goblin).zone() == Zone::Battlefield {
        let d = g.decide();
        if d.kind == DecisionKind::ChooseObject {
            assert_eq!(d.prompt.purpose, Purpose::Sacrifice);
            assert!(object_index(&d, bear).is_none());
            g.pick_object(goblin);
        }
    }
    for _ in 0..4 {
        if g.current().kind != DecisionKind::ManaPayment {
            break;
        }
        assert_eq!(g.s.object(goblin).zone(), Zone::Battlefield);
        g.choose(Choice(0));
    }
    assert_eq!(g.s.object(goblin).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(patron).zone(), Zone::Stack);
    assert_eq!(tapped(&g, &lands), 3, "and the goblin paid the fourth");
}

/// Offering is an additional cost (see CR 702.48a), so it is paid beside a madness cost, which it
/// reduces: {3}{U} less {1}{U} is {2}.
#[test]
fn offering_is_paid_beside_a_madness_cost() {
    let mut g = game(Payment::KeepMostPayable);
    let lands = islands(&mut g, 2);
    let goblin = g.give(g.me, BLUE_GOBLIN.name, Zone::Battlefield);
    let patron = g.give(g.me, MAD_PATRON.name, Zone::Hand);
    let discard = g.give(g.me, DISCARD.name, Zone::Hand);
    g.pick(cast(discard));
    for _ in 0..12 {
        if g.s.object(patron).zone() == Zone::Stack {
            break;
        }
        let d = g.current();
        let yes = index_of(&d, Opt::Yes).unwrap_or(Choice(0));
        g.choose(yes);
    }
    assert_eq!(g.s.object(patron).zone(), Zone::Stack);
    assert_eq!(g.s.object(goblin).zone(), Zone::Graveyard);
    assert_eq!(tapped(&g, &lands), 2);
}

/// One token of a stack of like tokens is sacrificed for offering, and for emerge, and the rest
/// stay.
#[test]
fn one_token_of_a_stack_is_sacrificed() {
    for spell in [&PATRON, &EMERGER] {
        let (t, mut s) = large_game_of(&CARDS, DECK);
        let me = refresh_and_decide(&t, &mut s).player;
        let stack = put_token_stack_on_battlefield(&t, &mut s, me, &BLUE_GOBLIN, 5);
        put_token_stack_on_battlefield(&t, &mut s, me, &ISLAND, 8);
        let card = *(s.library(me).iter())
            .find(|&&slot| s.definition_name(&t, slot) == spell.name)
            .expect("one in the library");
        s.move_object(
            &mut Sink::off(),
            card,
            Zone::Hand,
            vellum_kernel::zone::Place::Top,
        )
        .unwrap();
        let mut x = Scratch::new();
        while s.object(card).zone() != Zone::Stack || matches!(s.pending(), Pending::Casting(_)) {
            let d = refresh_and_decide(&t, &mut s);
            let at = (0..d.len())
                .position(|i| match d.candidates.option(Choice::at(i)) {
                    Some(Opt::Cast { slot, costs, .. }) => slot == card && costs == OFFERED,
                    _ => false,
                })
                .unwrap_or(0);
            apply(&mut s, &t, &mut x, &mut Replay, Choice::at(at));
        }
        assert_eq!(s.multiplicity(stack), 4, "{}", spell.name);
    }
}

/// A game with `lands` islands, the giver, the permanents `with`, and a patron in hand: the game,
/// the islands, the slots of `with` and the patron.
fn given_emerge(lands: usize, with: &[&str]) -> (Game, Vec<Slot>, Vec<Slot>, Slot) {
    let mut g = game(Payment::KeepMostPayable);
    let lands = islands(&mut g, lands);
    g.give(g.me, GIVER.name, Zone::Battlefield);
    let with = with
        .iter()
        .map(|name| g.give(g.me, name, Zone::Battlefield))
        .collect();
    let patron = g.give(g.me, PATRON.name, Zone::Hand);
    (g, lands, with, patron)
}

fn offers_both(lands: usize, with: &[&str]) -> bool {
    let (mut g, _, _, patron) = given_emerge(lands, with);
    index_of(&g.current(), paying(patron, BOTH)).is_some()
}

/// Offering is an additional cost (see CR 702.48a) and emerge an alternative one (see CR
/// 702.119a), so both are paid: {4}{U}{U} less {1}{U} for the Goblin and {2} for the Bear.
#[test]
fn offering_is_paid_beside_a_given_emerge_cost() {
    let with = [BLUE_GOBLIN.name, BEAR.name];
    assert!(!offers_both(1, &with));
    let (mut g, lands, given, patron) = given_emerge(2, &with);
    g.pick(paying(patron, BOTH));
    assert_eq!(g.s.object(patron).zone(), Zone::Stack);
    for slot in given {
        assert_eq!(g.s.object(slot).zone(), Zone::Graveyard);
    }
    assert_eq!(tapped(&g, &lands), 2);
}

#[test]
fn one_permanent_is_not_sacrificed_for_both_costs() {
    assert!(!offers_both(8, &[BLUE_GOBLIN.name]));
    // A Bear is no Goblin, so two of them pay for emerge alone.
    assert!(!offers_both(8, &[BEAR.name, BEAR.name]));
    assert!(offers_both(2, &[BLUE_GOBLIN.name, BLUE_GOBLIN.name]));
}

/// {2}{U}{U}{U}{U}{U} takes all of {4}{U}{U} off as an offering, and its mana value of 7 takes
/// only the {4} off for emerge. The other Goblin takes nothing off for either.
#[test]
fn each_permanent_reduces_the_cost_it_was_chosen_for() {
    let with = [HUGE_GOBLIN.name, FREE_GOBLIN.name];
    for (lands, first, spent) in [(0, 0, 0), (2, 0, 0), (2, 1, 2)] {
        let (mut g, lands, given, patron) = given_emerge(lands, &with);
        g.pick(paying(patron, BOTH));
        if !lands.is_empty() {
            let d = g.decide();
            assert_eq!(d.kind, DecisionKind::ChooseObject);
            assert_eq!(d.prompt.purpose, Purpose::Sacrifice);
            assert_eq!(d.len(), 2);
            g.pick_object(given[first]);
        }
        // With no land, only the first choice that a second can complete was offered.
        assert_eq!(g.s.object(patron).zone(), Zone::Stack);
        for slot in given {
            assert_eq!(g.s.object(slot).zone(), Zone::Graveyard);
        }
        assert_eq!(tapped(&g, &lands), spent);
    }
}

/// See CR 702.48a: the offering lets the spell be cast "any time you could cast an instant", for
/// whichever cost, and the emerge cost alone does not.
#[test]
fn an_emerge_cost_paid_beside_offering_is_paid_at_instant_speed() {
    let (mut g, _, _, patron) = given_emerge(8, &[BLUE_GOBLIN.name, BEAR.name]);
    let ways = |g: &mut Game| {
        let d = g.current();
        [Castings::NONE.with_emerge(), BOTH].map(|c| index_of(&d, paying(patron, c)).is_some())
    };
    assert_eq!(ways(&mut g), [true, true]);
    g.at(g.me, TurnStep::Upkeep);
    assert_eq!(ways(&mut g), [false, true]);
}

/// A permanent chosen for the first cost taps for mana before both are sacrificed, as one chosen
/// for a single cost does (see CR 601.2g).
#[test]
fn a_permanent_chosen_for_either_cost_still_taps_for_mana() {
    let (mut g, lands, given, patron) = given_emerge(1, &[MANA_GOBLIN.name, BEAR.name]);
    g.pick(paying(patron, BOTH));
    assert_eq!(g.s.object(patron).zone(), Zone::Stack);
    for slot in given {
        assert_eq!(g.s.object(slot).zone(), Zone::Graveyard);
    }
    assert_eq!(tapped(&g, &lands), 1);
}

/// A stack of like tokens pays both costs with a token each, and the rest stay.
#[test]
fn two_tokens_of_a_stack_are_sacrificed_for_both_costs() {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let me = refresh_and_decide(&t, &mut s).player;
    let stack = put_token_stack_on_battlefield(&t, &mut s, me, &BLUE_GOBLIN, 5);
    put_token_stack_on_battlefield(&t, &mut s, me, &ISLAND, 2);
    let mut from_library = |name: &str, zone| {
        let slot = *(s.library(me).iter())
            .find(|&&slot| s.definition_name(&t, slot) == name)
            .expect("one in the library");
        s.move_object(
            &mut Sink::off(),
            slot,
            zone,
            vellum_kernel::zone::Place::Top,
        )
        .unwrap();
        slot
    };
    from_library(GIVER.name, Zone::Battlefield);
    let card = from_library(PATRON.name, Zone::Hand);
    let mut x = Scratch::new();
    let mut picked = false;
    while !picked || matches!(s.pending(), Pending::Casting(_)) {
        let d = refresh_and_decide(&t, &mut s);
        let at = (0..d.len()).position(|i| match d.candidates.option(Choice::at(i)) {
            Some(Opt::Cast { slot, costs, .. }) => slot == card && costs == BOTH,
            _ => false,
        });
        assert!(picked || at.is_some(), "the cast is offered");
        picked = true;
        apply(&mut s, &t, &mut x, &mut Replay, Choice::at(at.unwrap_or(0)));
    }
    assert_eq!(s.object(card).zone(), Zone::Stack);
    assert_eq!(s.multiplicity(stack), 3);
}
