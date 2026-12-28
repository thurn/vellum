//! Beam me up that an effect gives the cards in a graveyard ([`Modification::GrantBeamMeUp`]), and
//! creatures that can't be beamed up ([`PermanentRule::CantBeBeamedUp`], CR 702.196b), with
//! test-only cards.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast, index_of, object_index};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::{TurnStep, Zone};
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

/// A card that costs {1}, with no beam me up of its own.
const ONE: Face = Face::EMPTY.cost(ManaCost::generic(1));

/// "You gain 1 life."
static SIGNAL: CardDef = card(
    "Test Granted Signal",
    &[ONE
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);
/// "You gain 1 life. Beam me up {1}"
static PRINTED: CardDef = card(
    "Test Printed Signal",
    &[ONE
        .types(Types::INSTANT)
        .casting(&[CastingOption::beam_me_up(ManaCost::generic(1))])
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);
/// "As an additional cost to cast this spell, sacrifice a creature. You gain 1 life."
static TOLL: CardDef = card(
    "Test Toll Signal",
    &[ONE
        .types(Types::INSTANT)
        .additional_cost(&[CostPart::sacrifice(creature())])
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);
/// {X}{1}: "You gain X life."
static MANY: CardDef = card(
    "Test Many Signals",
    &[Face::EMPTY
        .cost(mana("{X}{1}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&Effect::GainLife {
            player: you(),
            amount: Amount::X,
        })])],
);
/// An instant with no mana cost.
static COSTLESS: CardDef = card(
    "Test Costless Signal",
    &[Face::EMPTY
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);
/// A vanilla 2/2 for {1}.
static BEAR: CardDef = card(
    "Test Granted Bear",
    &[ONE.types(Types::CREATURE).power_toughness(2, 2)],
);
/// "During your main phase, each card in your graveyard has beam me up. The beam me up cost is equal
/// to that spell's mana cost. This creature can't be beamed up to cast a spell this way."
static ENGINEER: CardDef = card(
    "Test Engineer",
    &[ONE
        .types(Types::CREATURE)
        .power_toughness(2, 3)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[yours(), Filter::InZone(Zone::Graveyard)])),
            condition: Some(during(
                Some(Players::You),
                TurnPoint::Phase(TurnPhase::Main),
            )),
            modifications: &[Modification::GrantBeamMeUp {
                exclude_source: true,
            }],
        })])],
);
/// "Enchanted creature can't be beamed up."
static STRANDED: CardDef = card(
    "Test Stranded",
    &[Face {
        subtypes: vellum_card::SubtypeWords::new(Subtypes::of(&[Subtype::Aura])),
        ..ONE.types(Types::ENCHANTMENT)
    }
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::OfPermanents {
                permanents: Objects::AttachedTo,
                rule: PermanentRule::CantBeBeamedUp,
            },
            when: When::AsUsual,
        }),
    ])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &SIGNAL, &PRINTED, &TOLL, &MANY, &COSTLESS, &BEAR, &ENGINEER, &STRANDED,
]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, SIGNAL.name),
    (2, PRINTED.name),
    (2, TOLL.name),
    (2, MANY.name),
    (2, COSTLESS.name),
    (4, BEAR.name),
    (2, ENGINEER.name),
    (2, STRANDED.name),
];

/// A game in P0's main phase, where they control `lands` lands.
fn game(lands: usize) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..lands {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    g
}

/// The cast of the card in `slot` for the beam me up an effect gives it.
fn granted(g: &Game, slot: Slot) -> Opt {
    let (number, _) = (g.t.keyed_grants().beam_me_up())
        .next()
        .expect("the engineer's beam me up is among the game's grants");
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::NONE.with_keyed(number),
    }
}

/// The cast of the card in `slot` for the beam me up it prints.
const fn printed(slot: Slot) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

fn offered(g: &mut Game, slot: Slot) -> bool {
    let cast = granted(g, slot);
    index_of(&g.current(), cast).is_some()
}

/// Answers each decision of the cast that chooses no object with its first candidate, until a
/// player has priority or a permanent is to be chosen.
fn until_a_permanent_is_chosen(g: &mut Game) {
    while !matches!(
        g.current().kind,
        DecisionKind::Priority | DecisionKind::ChooseObject
    ) {
        g.choose(Choice(0));
    }
}

fn zone(g: &Game, slot: Slot) -> Zone {
    g.s.object(slot).zone()
}

#[test]
fn it_costs_the_mana_cost_and_a_creature_other_than_its_source() {
    let mut g = game(1);
    let engineer = g.give(g.me, ENGINEER.name, Zone::Battlefield);
    let spell = g.give(g.me, SIGNAL.name, Zone::Graveyard);
    assert!(!offered(&mut g, spell), "its source can't be returned");
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    assert!(offered(&mut g, spell));
    assert!(index_of(&g.current(), cast(spell)).is_none());
    let cast = granted(&g, spell);
    g.pick(cast);
    until_a_permanent_is_chosen(&mut g);
    if g.current().kind == DecisionKind::ChooseObject {
        assert!(object_index(&g.current(), engineer).is_none());
        g.pick_object(bear);
    }
    assert_eq!(zone(&g, bear), Zone::Hand);
    assert_eq!(zone(&g, engineer), Zone::Battlefield);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 21);
    assert_eq!(zone(&g, spell), Zone::Exile);
}

#[test]
fn it_is_not_offered_without_the_mana_cost() {
    let mut g = game(0);
    g.give(g.me, ENGINEER.name, Zone::Battlefield);
    g.give(g.me, BEAR.name, Zone::Battlefield);
    let spell = g.give(g.me, SIGNAL.name, Zone::Graveyard);
    assert!(!offered(&mut g, spell));
}

#[test]
fn cards_have_it_only_in_the_main_phases_of_their_players_turn() {
    let mut g = game(1);
    g.give(g.me, ENGINEER.name, Zone::Battlefield);
    g.give(g.me, BEAR.name, Zone::Battlefield);
    let spell = g.give(g.me, SIGNAL.name, Zone::Graveyard);
    for (yours, step, has) in [
        (true, TurnStep::Upkeep, false),
        (true, TurnStep::PrecombatMain, true),
        (true, TurnStep::BeginningOfCombat, false),
        (true, TurnStep::PostcombatMain, true),
        (true, TurnStep::End, false),
        (false, TurnStep::PrecombatMain, false),
    ] {
        g.at(if yours { g.me } else { g.them }, step);
        g.current();
        let castable = crate::facade::casting::castable_from_graveyard(&g.s, &g.t, g.me);
        assert_eq!(castable.contains(spell), has, "{yours} {step:?}");
    }
}

#[test]
fn its_source_pays_for_the_beam_me_up_that_a_card_prints() {
    let mut g = game(1);
    let engineer = g.give(g.me, ENGINEER.name, Zone::Battlefield);
    let spell = g.give(g.me, PRINTED.name, Zone::Graveyard);
    assert!(!offered(&mut g, spell));
    assert!(index_of(&g.current(), printed(spell)).is_some());
    g.pick(printed(spell));
    until_a_permanent_is_chosen(&mut g);
    assert_eq!(zone(&g, engineer), Zone::Hand);
}

/// Each source gives the card a beam me up of its own, which the other source can pay for.
#[test]
fn of_two_sources_either_can_be_returned() {
    let mut g = game(1);
    let first = g.give(g.me, ENGINEER.name, Zone::Battlefield);
    let second = g.give(g.me, ENGINEER.name, Zone::Battlefield);
    g.s.board().set_tapped(second, true);
    let spell = g.give(g.me, SIGNAL.name, Zone::Graveyard);
    assert!(offered(&mut g, spell));
    let cast = granted(&g, spell);
    g.pick(cast);
    until_a_permanent_is_chosen(&mut g);
    let choice = g.current();
    assert_eq!(choice.kind, DecisionKind::ChooseObject);
    assert!(object_index(&choice, first).is_some());
    assert!(object_index(&choice, second).is_some());
}

/// The source can still pay another part of the spell's cost, and then the other creature is the
/// one returned.
#[test]
fn its_source_can_pay_another_part_of_the_cost() {
    let mut g = game(1);
    let engineer = g.give(g.me, ENGINEER.name, Zone::Battlefield);
    let spell = g.give(g.me, TOLL.name, Zone::Graveyard);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    assert!(offered(&mut g, spell));
    let cast = granted(&g, spell);
    g.pick(cast);
    until_a_permanent_is_chosen(&mut g);
    assert_eq!(g.current().kind, DecisionKind::Priority, "each is forced");
    assert_eq!(zone(&g, bear), Zone::Hand);
    assert_eq!(zone(&g, engineer), Zone::Graveyard);
}

/// See CR 702.196b.
#[test]
fn an_enchanted_creature_that_cant_be_beamed_up_pays_neither_kind() {
    let mut g = game(1);
    g.give(g.me, ENGINEER.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let spell = g.give(g.me, PRINTED.name, Zone::Graveyard);
    let aura = g.give(g.them, STRANDED.name, Zone::Battlefield);
    g.s.board().attach(aura, bear);
    assert!(!offered(&mut g, spell));
    g.pick(printed(spell));
    until_a_permanent_is_chosen(&mut g);
    assert_eq!(g.current().kind, DecisionKind::Priority, "one can pay");
    assert_eq!(zone(&g, bear), Zone::Battlefield);
}

#[test]
fn a_creature_can_be_beamed_up_once_the_aura_is_gone() {
    let mut g = game(1);
    g.give(g.me, ENGINEER.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let spell = g.give(g.me, SIGNAL.name, Zone::Graveyard);
    let aura = g.give(g.them, STRANDED.name, Zone::Battlefield);
    g.s.board().attach(aura, bear);
    assert!(!offered(&mut g, spell));
    g.s.move_object(&mut Sink::off(), aura, Zone::Graveyard, Place::Top)
        .unwrap();
    g.main(g.me);
    assert!(offered(&mut g, spell));
}

/// See CR 118.6: "Some objects have no mana cost. This represents an unpayable cost."
#[test]
fn a_creature_card_and_a_card_with_no_mana_cost_are_not_cast_for_it() {
    let mut g = game(2);
    g.give(g.me, ENGINEER.name, Zone::Battlefield);
    g.give(g.me, BEAR.name, Zone::Battlefield);
    let creature = g.give(g.me, BEAR.name, Zone::Graveyard);
    let costless = g.give(g.me, COSTLESS.name, Zone::Graveyard);
    assert!(!offered(&mut g, creature));
    assert!(!offered(&mut g, costless));
}

#[test]
fn an_x_in_the_mana_cost_is_announced() {
    let mut g = game(4);
    g.give(g.me, ENGINEER.name, Zone::Battlefield);
    g.give(g.me, BEAR.name, Zone::Battlefield);
    let spell = g.give(g.me, MANY.name, Zone::Graveyard);
    let cast = granted(&g, spell);
    g.pick(cast);
    let announced = g.current();
    assert_eq!(announced.kind, DecisionKind::X);
    let most = Choice::at(announced.candidates.len() - 1);
    g.choose(most);
    until_a_permanent_is_chosen(&mut g);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 23);
}
