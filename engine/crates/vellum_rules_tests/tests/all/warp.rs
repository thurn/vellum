//! Warp through ordinary casting and end-step decisions.

use vellum_card::effect::build::{create_copy, target, you};
use vellum_card::{
    Amount, CastingKind, CostAction, CostPart, Effect, Objects, OptionKind, Players, Recipients,
    RuleChange,
};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::{
    Ability, CardDef, CastingOption, Castings, Face, FaceIx, Keywords, ManaCost, TargetSpec, Types,
};
use crate::facade::filter::{Evaluate, Filter};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{self, Reason};
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{CardTable, Choice, Decklist, Opt, Profile};

static WARPER: CardDef = CardDef {
    name: "Test Warper",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        cost: ManaCost::new(1, [1, 0, 0, 0, 0, 0]),
        types: Types::CREATURE,
        // Without flash an end-step cast would fail even if warp allowed it that turn.
        keywords: Keywords::FLASH,
        power: Some(2),
        toughness: Some(2),
        casting: &[CastingOption::warp(ManaCost::new(0, [1, 0, 0, 0, 0, 0]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// "Creature cards in your hand have warp {0}."
static GIVER: CardDef = vellum_card::card(
    "Test Warp Giver",
    &[Face {
        cost: ManaCost::generic(9),
        types: Types::ARTIFACT,
        abilities: &[Ability::rule_change(&RuleChange::hand_has_warp(
            Filter::Types(Types::CREATURE),
            ManaCost::NONE,
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// A {7} 4/4 with flash and no warp of its own.
static BIG: CardDef = vellum_card::card(
    "Test Big Creature",
    &[Face {
        cost: ManaCost::generic(7),
        types: Types::CREATURE,
        keywords: Keywords::FLASH,
        power: Some(4),
        toughness: Some(4),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// A {0} 1/1 whose warp {0} works from the graveyard too.
static CLIMBER: CardDef = vellum_card::card(
    "Test Graveyard Warper",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::cast_self_using(Zone::Graveyard, OptionKind::Warp)],
        casting: &[CastingOption::Warp {
            cost: ManaCost::NONE,
            parts: &[CostPart::Life(2)],
        }],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// {0} instant: "As an additional cost to cast this spell, choose a creature you control or a
/// warped creature card you own in exile. This spell deals damage equal to its power to you."
static CHOOSER: CardDef = vellum_card::card(
    "Test Chooser",
    &[Face {
        types: Types::INSTANT,
        additional_cost: &[CostPart::choose(&Objects::And(
            &Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
            },
            &Objects::All {
                zone: Zone::Exile,
                filter: Filter::All(&[
                    Filter::Warped,
                    Filter::Types(Types::CREATURE),
                    Filter::Owned(&Players::You),
                ]),
            },
        ))],
        abilities: &[Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Players(Players::You),
            amount: Amount::Power(Objects::Paid(CostAction::Choose)),
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// {0}: "Create a token that's a copy of target creature."
static COPIER: CardDef = vellum_card::card(
    "Test Warp Copier",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::creature()])
            .effect(&create_copy(you(), target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &WARPER]);
const DECK: &Decklist = &[(35, "Test Land"), (5, "Test Warper")];

static GIVEN_CARDS: CardTable =
    CardTable::new(&[&LAND, &WARPER, &GIVER, &BIG, &CLIMBER, &CHOOSER, &COPIER]);
const GIVEN_DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Warper"),
    (2, "Test Warp Giver"),
    (2, "Test Big Creature"),
    (1, "Test Graveyard Warper"),
    (2, "Test Chooser"),
    (1, "Test Warp Copier"),
];
/// The cast for the warp cost a rule change gives.
const GIVEN: Castings = Castings::NONE.with_keyed(1);
const WARP: Castings = Castings::only(0);

fn cast_with(slot: Slot, costs: Castings) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    }
}

fn warp_from_hand() -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let slot = g.give(g.me, WARPER.name, Zone::Hand);
    g.give(g.me, LAND.name, Zone::Battlefield);
    let decision = g.decide();
    assert!(index_of(&decision, cast_with(slot, Castings::NONE)).is_none());
    g.pick(cast_with(slot, WARP));
    assert_eq!(g.s.stack()[0].costs(), WARP);
    g.pass_both();
    assert_eq!(g.s.object(slot).zone(), Zone::Battlefield);
    assert_eq!(g.s.delayed().len(), 1);
    (g, slot)
}

fn resolve_at_end_step(g: &mut Game) {
    while g.s.stack().is_empty() {
        assert!(g.s.turn().step() < TurnStep::End);
        g.current();
        g.choose(Choice(0));
    }
    assert_eq!(g.s.turn().step(), TurnStep::End);
    g.pass_both();
}

fn to_next_turn(g: &mut Game) {
    let turn = g.s.turn().number();
    for _ in 0..40 {
        g.decide();
        if g.s.turn().number() != turn {
            return;
        }
        g.choose(Choice(0));
        if g.s.turn().number() != turn {
            return;
        }
    }
    panic!("the test did not reach the next turn");
}

#[test]
fn warp_exiles_and_allows_only_its_owner_to_recast_on_a_later_turn() {
    let (mut g, slot) = warp_from_hand();
    for _ in 0..2 {
        // Give each player enough mana to cast the card at instant speed.
        g.give(g.me, LAND.name, Zone::Battlefield);
        g.give(g.them, LAND.name, Zone::Battlefield);
    }
    // The opponent controls the permanent as it is exiled.
    g.s.board().set_controller(slot, g.them);
    resolve_at_end_step(&mut g);

    assert_eq!(g.s.object(slot).zone(), Zone::Exile);
    let permission = g.s.cast_permissions().next().unwrap();
    assert_eq!(permission.terms.player, g.me);
    assert_eq!(permission.card, g.s.object_ref(slot));
    g.s.board().set_priority(g.me);
    assert!(!g.offers_cast(slot));
    // An otherwise identical creature in hand demonstrates that flash and mana suffice.
    let in_hand = g.give(g.me, WARPER.name, Zone::Hand);
    assert!(index_of(&g.current(), cast_with(in_hand, Castings::NONE)).is_some());

    to_next_turn(&mut g);
    g.main(g.them);
    assert!(!g.offers_cast(slot));
    g.s.board().set_priority(g.me);
    assert!(index_of(&g.current(), cast_with(slot, Castings::NONE)).is_some());

    to_next_turn(&mut g);
    g.main(g.me);
    assert!(index_of(&g.current(), cast_with(slot, WARP)).is_none());
    g.pick(cast_with(slot, Castings::NONE));
    g.pass_both();
    assert_eq!(g.s.object(slot).zone(), Zone::Battlefield);
    assert!(g.s.cast_permissions().next().is_none());
    assert!(g.s.delayed().is_empty());
    to_next_turn(&mut g);
    assert_eq!(g.s.object(slot).zone(), Zone::Battlefield);
}

#[test]
fn warp_does_not_exile_a_permanent_that_died() {
    let (mut g, slot) = warp_from_hand();
    event::move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        slot,
        Zone::Graveyard,
        Reason::Effect,
    )
    .unwrap();
    resolve_at_end_step(&mut g);
    assert_eq!(g.s.object(slot).zone(), Zone::Graveyard);
    assert!(g.s.cast_permissions().next().is_none());
}

#[test]
fn warp_does_not_exile_a_permanent_that_left_and_returned() {
    let (mut g, slot) = warp_from_hand();
    for zone in [Zone::Exile, Zone::Battlefield] {
        event::move_one(&mut g.s, &g.t, &mut g.x.events, slot, zone, Reason::Effect).unwrap();
    }
    resolve_at_end_step(&mut g);
    assert_eq!(g.s.object(slot).zone(), Zone::Battlefield);
    assert!(g.s.cast_permissions().next().is_none());
}

#[test]
fn warp_renders_its_cost_and_reminder() {
    assert_eq!(
        vellum_card::render::render_face(&WARPER, FaceIx::FRONT),
        "Flash\nWarp {W} (You may cast this card from your hand for its warp cost. \
         Exile this creature at the beginning of the next end step, then you may cast \
         it from exile on a later turn.)"
    );
}

fn given_game() -> Game {
    Game::with(&GIVEN_CARDS, GIVEN_DECK, Profile::EXACT)
}

fn offered(g: &mut Game, slot: Slot, costs: Castings) -> bool {
    index_of(&g.current(), cast_with(slot, costs)).is_some()
}

/// Whether `filter` accepts `slot`, read for this game's first player.
fn is(g: &Game, filter: Filter, slot: Slot) -> bool {
    filter.matches(&g.s, &g.t, slot, g.me, &vellum_card::Words::NONE)
}

#[test]
fn a_rule_gives_warp_to_its_controllers_hand_alone() {
    let mut g = given_game();
    let mine = g.give(g.me, BIG.name, Zone::Hand);
    let theirs = g.give(g.them, BIG.name, Zone::Hand);
    let dead = g.give(g.me, BIG.name, Zone::Graveyard);
    assert!(!is(&g, Filter::HasWarp, mine) && !offered(&mut g, mine, GIVEN));
    g.give(g.me, GIVER.name, Zone::Battlefield);
    assert!(offered(&mut g, mine, GIVEN));
    assert!(!offered(&mut g, dead, GIVEN));
    assert!(is(&g, Filter::HasWarp, mine));
    assert!(!is(&g, Filter::HasWarp, theirs) && !is(&g, Filter::HasWarp, dead));
}

#[test]
fn an_opponents_rule_gives_my_hand_no_warp() {
    let mut g = given_game();
    let mine = g.give(g.me, BIG.name, Zone::Hand);
    g.give(g.them, GIVER.name, Zone::Battlefield);
    assert!(!offered(&mut g, mine, GIVEN) && !is(&g, Filter::HasWarp, mine));
}

/// Two permanents that give the same warp offer it once, beside the one the card prints.
#[test]
fn a_card_that_prints_warp_is_offered_both_costs_once_each() {
    let mut g = given_game();
    g.give(g.me, LAND.name, Zone::Battlefield);
    for _ in 0..2 {
        g.give(g.me, GIVER.name, Zone::Battlefield);
    }
    let slot = g.give(g.me, WARPER.name, Zone::Hand);
    assert!(offered(&mut g, slot, WARP) && offered(&mut g, slot, GIVEN));
    // Only one alternative cost is applied (see CR 118.9a).
    assert!(!offered(&mut g, slot, WARP.with_keyed(1)));
    let decision = g.current();
    let casts = (0..u16::try_from(decision.len()).unwrap())
        .filter(|&i| decision.candidates.option(Choice(i)) == Some(cast_with(slot, GIVEN)))
        .count();
    assert_eq!(casts, 1);
}

/// Casts the {7} creature for the warp its owner's artifact gives it, and takes the artifact away
/// before the spell resolves.
fn given_warp() -> (Game, Slot) {
    let mut g = given_game();
    let giver = g.give(g.me, GIVER.name, Zone::Battlefield);
    let slot = g.give(g.me, BIG.name, Zone::Hand);
    g.pick(cast_with(slot, GIVEN));
    event::move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        giver,
        Zone::Graveyard,
        Reason::Effect,
    )
    .unwrap();
    g.pass_both();
    assert_eq!(g.s.object(slot).zone(), Zone::Battlefield);
    (g, slot)
}

#[test]
fn a_given_warp_exiles_after_the_permanent_that_gave_it_left() {
    let (mut g, slot) = given_warp();
    assert!(g.s.paid(slot, CastingKind::Warp));
    resolve_at_end_step(&mut g);
    assert_eq!(g.s.object(slot).zone(), Zone::Exile);
    assert!(is(&g, Filter::Warped, slot));
    // It has no warp of its own, and nothing gives a card in exile warp.
    assert!(!is(&g, Filter::HasWarp, slot));
}

#[test]
fn a_card_is_warped_only_while_it_stays_where_its_warp_exiled_it() {
    let (mut g, slot) = given_warp();
    resolve_at_end_step(&mut g);
    assert!(is(&g, Filter::Warped, slot));
    for zone in [Zone::Hand, Zone::Exile] {
        event::move_one(&mut g.s, &g.t, &mut g.x.events, slot, zone, Reason::Effect).unwrap();
    }
    assert!(!is(&g, Filter::Warped, slot));
}

/// CR 707.2: a copy has no memory of what its original's spell paid.
#[test]
fn a_token_copy_of_a_warped_permanent_was_not_cast_for_warp() {
    let (mut g, slot) = given_warp();
    let copier = g.give(g.me, COPIER.name, Zone::Hand);
    g.pick(cast(copier));
    g.pass_both();
    let token = (g.s.battlefield().iter().copied())
        .find(|&other| other != slot && g.s.object(other).is_token())
        .expect("the token");
    assert!(g.s.paid(slot, CastingKind::Warp) && !g.s.paid(token, CastingKind::Warp));
}

#[test]
fn a_graveyard_warp_offers_only_the_warp_cost_and_only_to_one_who_can_pay_it() {
    let mut g = given_game();
    let slot = g.give(g.me, CLIMBER.name, Zone::Graveyard);
    assert!(offered(&mut g, slot, WARP));
    assert!(!offered(&mut g, slot, Castings::NONE));
    let theirs = g.give(g.them, CLIMBER.name, Zone::Graveyard);
    assert!(!g.offers_cast(theirs));
    g.pick(cast_with(slot, WARP));
    assert_eq!(g.s.player(g.me).life(), 18);
    g.pass_both();
    resolve_at_end_step(&mut g);
    assert_eq!(g.s.object(slot).zone(), Zone::Exile);
    assert!(is(&g, Filter::Warped, slot));
}

#[test]
fn a_cost_that_chooses_needs_a_creature_or_a_warped_card() {
    let mut g = given_game();
    let spell = g.give(g.me, CHOOSER.name, Zone::Hand);
    // Neither an opponent's creature nor a card in exile that no warp put there will do.
    g.give(g.them, BIG.name, Zone::Battlefield);
    g.give(g.me, WARPER.name, Zone::Exile);
    assert!(!offered(&mut g, spell, Castings::NONE));
    g.give(g.me, WARPER.name, Zone::Battlefield);
    assert!(offered(&mut g, spell, Castings::NONE));
}

/// Casts the chooser with the warped {7} 4/4 in exile chosen, and moves that card `to` a zone in
/// response.
fn chosen_in_exile(to: Option<Zone>) -> i64 {
    let (mut g, slot) = given_warp();
    resolve_at_end_step(&mut g);
    let spell = g.give(g.me, CHOOSER.name, Zone::Hand);
    g.s.board().set_priority(g.me);
    g.pick(cast(spell));
    if let Some(zone) = to {
        event::move_one(&mut g.s, &g.t, &mut g.x.events, slot, zone, Reason::Effect).unwrap();
    }
    g.pass_both();
    i64::from(g.s.player(g.me).life())
}

/// CR 608.2h: "if it's no longer in that zone ... the effect uses the object's last known
/// information."
#[test]
fn a_chosen_card_that_left_exile_still_has_its_power() {
    assert_eq!(chosen_in_exile(None), 16);
    assert_eq!(chosen_in_exile(Some(Zone::Library)), 16);
    assert_eq!(chosen_in_exile(Some(Zone::Hand)), 16);
}
