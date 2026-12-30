//! Turning a face-down permanent face up (CR 702.37, CR 702.168, CR 701.40): the manifest
//! route for a creature card's mana cost, the route of the card's morph, megamorph or disguise
//! cost, megamorph's +1/+1 counter, and disguise's ward {2}. Tested through decisions with
//! test-only cards.

use vellum_card::effect::build::{destroy, gain_life, target};
use vellum_card::{
    Ability, CardDef, CastingOption, Cost, Face, Filter, ManaCost, Players, TargetKind, TargetSpec,
    Trigger, Types,
};

use super::LAND;
use super::ability_removal::HUMBLE;
use super::cast::{Game, cast, index_of, object_index};
use crate::facade::card::{Castings, FaceIx};
use crate::facade::ids::Slot;
use crate::facade::state::{CounterKind, Memo, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Profile};

const W: ManaCost = ManaCost::new(0, [1, 0, 0, 0, 0, 0]);
const WW: ManaCost = ManaCost::new(0, [2, 0, 0, 0, 0, 0]);
const WWW: ManaCost = ManaCost::new(0, [3, 0, 0, 0, 0, 0]);

/// A 3/3 for {W}{W} with "Morph {W}".
static MORPH_BEAR: CardDef = vellum_card::definition::card(
    "Test Morph Bear",
    &[Face {
        types: Types::CREATURE,
        cost: WW,
        power: Some(3),
        toughness: Some(3),
        casting: &[CastingOption::Morph(Cost::mana(W))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A 3/3 for {W}{W}{W} with "Megamorph {W}" and "When this creature is turned face up, you
/// gain 1 life."
static MEGA: CardDef = vellum_card::definition::card(
    "Test Megamorph",
    &[Face {
        types: Types::CREATURE,
        cost: WWW,
        power: Some(3),
        toughness: Some(3),
        abilities: &[Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&GAIN_ONE)],
        casting: &[CastingOption::Megamorph(Cost::mana(W))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static GAIN_ONE: vellum_card::Effect = gain_life(Players::You, 1);

/// A 3/3 for {W} with "Megamorph {W}": both routes cost the same.
static EVEN_MEGA: CardDef = vellum_card::definition::card(
    "Test Even Megamorph",
    &[Face {
        types: Types::CREATURE,
        cost: W,
        power: Some(3),
        toughness: Some(3),
        casting: &[CastingOption::Megamorph(Cost::mana(W))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A 3/3 for {W}{W}{W} with "Disguise {W}".
static DISGUISER: CardDef = vellum_card::definition::card(
    "Test Disguiser",
    &[Face {
        types: Types::CREATURE,
        cost: WWW,
        power: Some(3),
        toughness: Some(3),
        casting: &[CastingOption::Disguise(Cost::mana(W))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A noncreature with morph is only a creature while face down.
static MORPH_LAND: CardDef = vellum_card::definition::card(
    "Test Morph Land",
    &[Face {
        types: Types::LAND,
        casting: &[CastingOption::Morph(Cost::mana(W))],
        ..Face::EMPTY
    }],
);

/// A free instant: "Destroy target creature."
static KILL: CardDef = vellum_card::definition::card(
    "Test Face Down Kill",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            )])
            .effect(&destroy(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &MORPH_BEAR,
    &MEGA,
    &EVEN_MEGA,
    &DISGUISER,
    &KILL,
    &HUMBLE,
    &MORPH_LAND,
]);

fn game() -> Game {
    let mut g = Game::with(
        &CARDS,
        &[
            (12, LAND.name),
            (2, MORPH_BEAR.name),
            (2, MEGA.name),
            (2, EVEN_MEGA.name),
            (2, DISGUISER.name),
            (2, KILL.name),
            (1, HUMBLE.name),
            (1, MORPH_LAND.name),
        ],
        Profile::EXACT,
    );
    let me = g.me;
    g.main(me);
    g
}

/// The card `name` on the battlefield face down, as manifested (`manifested`) or as a resolved
/// morph spell, with `lands` lands to pay with.
fn face_down(g: &mut Game, name: &str, manifested: bool, lands: usize) -> Slot {
    let me = g.me;
    for _ in 0..lands {
        g.give(me, LAND.name, Zone::Battlefield);
    }
    let slot = g.give(me, name, Zone::Battlefield);
    g.s.board().set_face(slot, FaceIx::DOWN);
    let memo = if manifested {
        Memo::Manifested
    } else {
        Memo::Morphed
    };
    g.s.board().remember(slot, memo).unwrap();
    slot
}

/// Turns the permanent in `slot` face up, choosing the route at `route` if asked which: 0 for
/// its mana cost, 1 for its face-down cast's cost. Returns whether it asked.
fn turn_up(g: &mut Game, slot: Slot, route: u16) -> bool {
    g.pick(Opt::TurnFaceUp(slot));
    let d = g.current();
    if d.kind == DecisionKind::PaymentPlan && d.about.contains(slot) {
        assert_eq!(d.len(), 2, "{d:?}");
        g.choose(Choice(route));
        true
    } else {
        false
    }
}

fn plus_ones(g: &Game, slot: Slot) -> u64 {
    vellum_kernel::UnsignedNumber::to_u64(g.s.counters_of(slot, CounterKind::PlusOne))
}

#[test]
fn a_manifested_creature_with_morph_offers_both_routes() {
    let mut g = game();
    let bear = face_down(&mut g, MORPH_BEAR.name, true, 2);
    assert!(turn_up(&mut g, bear, 1), "CR 701.40c");
    assert_eq!(g.s.object(bear).face(), FaceIx::FRONT);
}

#[test]
fn a_morph_spell_resolved_offers_only_its_morph_cost() {
    let mut g = game();
    let bear = face_down(&mut g, MORPH_BEAR.name, false, 2);
    assert!(!turn_up(&mut g, bear, 0));
    assert_eq!(g.s.object(bear).face(), FaceIx::FRONT);
}

#[test]
fn megamorph_turned_up_for_its_mana_cost_gets_no_counter() {
    let mut g = game();
    let mega = face_down(&mut g, MEGA.name, true, 3);
    assert!(turn_up(&mut g, mega, 0));
    assert_eq!(g.s.object(mega).face(), FaceIx::FRONT);
    assert_eq!(plus_ones(&g, mega), 0);
}

#[test]
fn megamorph_turned_up_for_its_megamorph_cost_has_the_counter_before_its_trigger_resolves() {
    let mut g = game();
    let mega = face_down(&mut g, MEGA.name, false, 1);
    assert!(!turn_up(&mut g, mega, 1));
    assert_eq!(g.s.object(mega).face(), FaceIx::FRONT);
    assert_eq!(plus_ones(&g, mega), 1, "CR 702.37b");
    assert_eq!(g.s.stack().len(), 1, "the turned-face-up trigger waits");
}

#[test]
fn equal_manifest_and_megamorph_costs_offer_one_route_which_pays_megamorph() {
    let mut g = game();
    let mega = face_down(&mut g, EVEN_MEGA.name, true, 1);
    assert!(!turn_up(&mut g, mega, 0), "one route");
    assert_eq!(plus_ones(&g, mega), 1);
}

#[test]
fn manifest_does_not_pay_an_equal_megamorph_cost_the_creature_lost() {
    let mut g = game();
    g.give(g.me, HUMBLE.name, Zone::Battlefield);
    let mega = face_down(&mut g, EVEN_MEGA.name, true, 1);
    assert!(!turn_up(&mut g, mega, 0));
    assert_eq!(g.s.object(mega).face(), FaceIx::FRONT);
    assert_eq!(plus_ones(&g, mega), 0);
}

#[test]
fn losing_creature_abilities_stops_disguise_but_a_land_keeps_morph_face_up() {
    let mut g = game();
    g.give(g.me, HUMBLE.name, Zone::Battlefield);
    let creature = face_down(&mut g, DISGUISER.name, true, 1);
    let land = face_down(&mut g, MORPH_LAND.name, true, 0);
    let d = g.current();
    assert!(index_of(&d, Opt::TurnFaceUp(creature)).is_none(), "{d:?}");
    assert!(index_of(&d, Opt::TurnFaceUp(land)).is_some(), "{d:?}");
}

#[test]
fn a_disguise_spell_is_a_face_down_two_two_with_ward_until_turned_up() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    for _ in 0..4 {
        g.give(me, LAND.name, Zone::Battlefield);
    }
    let card = g.give(me, DISGUISER.name, Zone::Hand);
    let d = g.current();
    let disguised = Opt::Cast {
        slot: card,
        face: FaceIx::DOWN_WARD,
        costs: Castings::NONE,
    };
    assert!(index_of(&d, disguised).is_some(), "{d:?}");
    g.pick(disguised);
    g.pass_both();
    let o = g.s.object(card);
    assert_eq!((o.zone(), o.face()), (Zone::Battlefield, FaceIx::DOWN_WARD));
    assert!(g.s.morphed(card) && !g.s.manifested(card));

    let kill = g.give(them, KILL.name, Zone::Hand);
    g.main(them);
    g.pick(cast(kill));
    while g.current().kind != DecisionKind::Priority {
        let d = g.current();
        g.choose(object_index(&d, card).unwrap_or(Choice(0)));
    }
    assert_eq!(g.s.stack().len(), 2, "the ward trigger is on the stack");
}

#[test]
fn a_disguised_permanent_turned_face_up_loses_ward() {
    let mut g = game();
    let them = g.them;
    let disguiser = face_down(&mut g, DISGUISER.name, false, 1);
    g.s.board().set_face(disguiser, FaceIx::DOWN_WARD);
    assert!(!turn_up(&mut g, disguiser, 0));
    assert_eq!(g.s.object(disguiser).face(), FaceIx::FRONT);
    let kill = g.give(them, KILL.name, Zone::Hand);
    g.main(them);
    g.pick(cast(kill));
    while g.current().kind != DecisionKind::Priority {
        let d = g.current();
        g.choose(object_index(&d, disguiser).unwrap_or(Choice(0)));
    }
    assert_eq!(g.s.stack().len(), 1, "no ward once face up");
}

/// How a card was cast face down is all the opponent learns of it: a disguise spell resolved
/// shows ward {2}, so the card behind it has disguise, and a morph spell resolved shows none, so
/// the card has morph or megamorph. Every world the opponent's search deals keeps that.
#[test]
fn the_opponent_deals_a_disguised_permanent_only_cards_with_disguise() {
    let mut g = game();
    let disguiser = face_down(&mut g, DISGUISER.name, false, 0);
    g.s.board().set_face(disguiser, FaceIx::DOWN_WARD);
    let bear = face_down(&mut g, MORPH_BEAR.name, false, 0);
    let observation = vellum_kernel::Observation::new(&g.s, g.them);
    let mut rng = vellum_kernel::rng::SplitMix64::new(7);
    for _ in 0..200 {
        let world = observation.determinize(&g.t, &mut rng);
        let name = |slot| g.t.def(world.card_behind(slot).unwrap()).name;
        assert_eq!(name(disguiser), DISGUISER.name);
        assert!(
            [MORPH_BEAR.name, MEGA.name, EVEN_MEGA.name, MORPH_LAND.name].contains(&name(bear))
        );
    }
}

/// "Enchant creature", "Morph {W}" and "As this Aura is turned face up, you may attach it to a
/// creature." It is black.
static DISGUISED_AURA: CardDef = vellum_card::definition::card(
    "Test Morph Aura",
    &[Face {
        types: Types::ENCHANTMENT,
        subtypes: vellum_card::SubtypeWords::new(vellum_card::Subtypes::of(&[
            vellum_card::Subtype::Aura,
        ])),
        colors: vellum_card::Colors::BLACK,
        cost: WWW,
        abilities: &[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::replacing(&vellum_card::Replacement::turned_face_up_attached(
                &Filter::Types(Types::CREATURE),
            )),
        ],
        casting: &[CastingOption::Morph(Cost::mana(W))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static HIDDEN: CardDef = vellum_card::definition::card(
    "Test Hexproof Creature",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .keywords(vellum_card::Keywords::HEXPROOF)],
);
static WARDED: CardDef = vellum_card::definition::card(
    "Test Warded Creature",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::static_ability(&vellum_card::LayerSpec {
            affected: vellum_card::Objects::This,
            condition: None,
            modifications: &[vellum_card::Modification::AddProtection(
                vellum_card::Protection::Colors(vellum_card::Colors::BLACK),
            )],
        })])],
);
static AURA_CARDS: CardTable = CardTable::new(&[&LAND, &DISGUISED_AURA, &HIDDEN, &WARDED]);

fn aura_game() -> Game {
    let deck = &[
        (20, LAND.name),
        (2, DISGUISED_AURA.name),
        (2, HIDDEN.name),
        (2, WARDED.name),
    ];
    let mut g = Game::with(&AURA_CARDS, deck, Profile::EXACT);
    g.main(g.me);
    g
}

/// The choice is no target, so an opponent's hexproof creature can be chosen, but a creature that the
/// Aura can't enchant is not offered. Nothing waits on the stack.
#[test]
fn an_aura_turned_face_up_attaches_to_a_creature_it_could_enchant() {
    let mut g = aura_game();
    let hidden = g.give(g.them, HIDDEN.name, Zone::Battlefield);
    let warded = g.give(g.me, WARDED.name, Zone::Battlefield);
    let aura = face_down(&mut g, DISGUISED_AURA.name, false, 1);
    g.pick(Opt::TurnFaceUp(aura));
    let d = g.current();
    assert_eq!(
        (d.kind, d.player),
        (DecisionKind::ChooseUpTo, g.me),
        "{d:?}"
    );
    assert!(index_of(&d, Opt::Object(hidden)).is_some(), "{d:?}");
    assert!(index_of(&d, Opt::Object(warded)).is_none(), "{d:?}");
    assert!(index_of(&d, Opt::Object(aura)).is_none(), "{d:?}");
    g.pick(Opt::Object(hidden));
    assert_eq!(g.s.object(aura).attached_to(), Some(hidden));
    assert_eq!(g.s.object(aura).zone(), Zone::Battlefield);
    assert!(g.s.stack().is_empty());
    assert!(!g.s.types(&g.t, aura).intersects(Types::CREATURE));
    g.s.check_invariants(&g.t).unwrap();
}

/// Declined, or with nothing it could enchant, it is put into its owner's graveyard (see CR 704.5m).
#[test]
fn an_aura_turned_face_up_and_left_unattached_goes_to_the_graveyard() {
    let mut g = aura_game();
    g.give(g.them, HIDDEN.name, Zone::Battlefield);
    let aura = face_down(&mut g, DISGUISED_AURA.name, false, 1);
    g.pick(Opt::TurnFaceUp(aura));
    g.pick(Opt::Done);
    assert_eq!(g.decide().kind, DecisionKind::Priority);
    assert_eq!(g.s.object(aura).zone(), Zone::Graveyard);

    let mut g = aura_game();
    g.give(g.them, WARDED.name, Zone::Battlefield);
    let aura = face_down(&mut g, DISGUISED_AURA.name, false, 1);
    g.pick(Opt::TurnFaceUp(aura));
    assert_eq!(g.decide().kind, DecisionKind::Priority, "nothing to ask");
    assert_eq!(g.s.object(aura).zone(), Zone::Graveyard);
}
