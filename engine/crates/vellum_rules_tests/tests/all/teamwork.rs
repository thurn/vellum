//! Teamwork ([CR 702.194a]): "As an additional cost to cast this spell, you may tap any number of
//! creatures you control with total power N or more." What may pay it beside a crew cost's rules
//! and the spell's mana, and "becomes tapped to pay a teamwork cost".
//!
//! [CR 702.194a]: https://yawgatog.com/resources/magic-rules/#R702194a

use vellum_card::prelude::*;
use vellum_card::{Castings, FaceIx, Subject};

use super::LAND;
use super::cast::{BEAR, Game};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

/// A {0} sorcery with teamwork 2: "You gain 1 life. If it was cast using teamwork, you gain 5 life."
static RALLY: CardDef = card("Test Rally", &[spell(ManaCost::NONE, Keywords::NONE)]);

/// The same for {G}.
static GREEN_RALLY: CardDef = card("Test Green Rally", &[spell(mana("{G}"), Keywords::NONE)]);

/// The same for {1}, with convoke.
static SHARED_RALLY: CardDef = card(
    "Test Shared Rally",
    &[spell(mana("{1}"), Keywords::CONVOKE)],
);

const EFFECT: Effect = sequence(&[
    gain_life(Players::You, 1),
    if_then(
        Condition::Paid(CastingKind::Teamwork),
        &gain_life(Players::You, 5),
    ),
]);
const ABILITIES: &[Ability] = &[Ability::spell().effect(&EFFECT)];
const TWO: &[CastingOption] = &[CastingOption::Teamwork(2)];

const fn spell(cost: ManaCost, keywords: Keywords) -> Face {
    Face {
        types: Types::SORCERY,
        cost,
        keywords,
        casting: TWO,
        abilities: ABILITIES,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

/// "Whenever this creature becomes tapped to pay a teamwork cost, you gain 1 life."
static AGENT: CardDef = card(
    "Test Agent",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[
            Ability::triggered(&Trigger::tapped_for_teamwork(Subject::This))
                .effect(&gain_life(Players::You, 1)),
        ])],
);

static VEHICLE: CardDef = card(
    "Test Vehicle",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .power_toughness(3, 3)
        .abilities(&[Ability::crew(2)])],
);

static CUFFS: CardDef = card(
    "Test Cuffs",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&ATTACHED_CANT_CREW)])],
);

/// "This creature crews Vehicles as though its power were 2 greater."
static HELMSMAN: CardDef = card(
    "Test Helmsman",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::rule_change(&crews_with(
            Objects::This,
            CrewPower::PlusToCrew(2),
        ))])],
);

static WRETCH: CardDef = card(
    "Test Wretch",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(-1, 3)],
);

static DRUID: CardDef = card(
    "Test Druid",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &RALLY,
    &GREEN_RALLY,
    &SHARED_RALLY,
    &VEHICLE,
    &CUFFS,
    &HELMSMAN,
    &WRETCH,
    &DRUID,
]);
const DECK: &Decklist = &[
    (20, "Test Land"),
    (6, "Test Bear"),
    (2, "Test Rally"),
    (2, "Test Green Rally"),
    (2, "Test Shared Rally"),
    (2, "Test Vehicle"),
    (2, "Test Cuffs"),
    (2, "Test Helmsman"),
    (2, "Test Wretch"),
    (2, "Test Druid"),
];

/// The game with a creature that asks whether it was tapped for teamwork.
static WATCHED_CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &RALLY, &AGENT]);
const WATCHED_DECK: &Decklist = &[
    (30, "Test Land"),
    (4, "Test Bear"),
    (2, "Test Rally"),
    (4, "Test Agent"),
];

fn cast(slot: Slot, costs: Castings) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    }
}

const TEAMWORK: Castings = Castings::only(0);

fn offers(g: &mut Game, slot: Slot, costs: Castings) -> bool {
    let d = g.decide();
    (0..d.len()).any(|i| d.candidates.option(Choice::at(i)) == Some(cast(slot, costs)))
}

fn life(g: &Game) -> i64 {
    i64::from(g.s.player(g.me).life())
}

/// The game with `creatures` on the caster's battlefield and `rally` in their hand.
fn game(rally: &str, creatures: &[&str]) -> (Game, Slot, Vec<Slot>) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let creatures = (creatures.iter())
        .map(|name| g.give(me, name, Zone::Battlefield))
        .collect();
    let rally = g.give(me, rally, Zone::Hand);
    (g, rally, creatures)
}

#[test]
fn the_cost_is_optional_and_read_as_the_spell_resolves() {
    let (mut g, rally, creatures) = game("Test Rally", &["Test Bear"]);
    assert!(offers(&mut g, rally, Castings::NONE));
    g.pick(cast(rally, TEAMWORK));
    assert!(g.s.object(creatures[0]).is_tapped());
    g.pass_both();
    assert_eq!(life(&g), 26);

    let me = g.me;
    let other = g.give(me, "Test Rally", Zone::Hand);
    assert!(
        !offers(&mut g, other, TEAMWORK),
        "the only creature is tapped"
    );
    g.pick(cast(other, Castings::NONE));
    g.pass_both();
    assert_eq!(life(&g), 27);
}

/// What a card says of crewing is not said of teamwork.
#[test]
fn a_crew_rule_changes_nothing_for_teamwork() {
    let (mut g, rally, creatures) = game("Test Rally", &["Test Bear", "Test Cuffs"]);
    g.s.board().attach(creatures[1], creatures[0]);
    assert!(offers(&mut g, rally, TEAMWORK));

    let (mut g, rally, _) = game("Test Rally", &["Test Helmsman", "Test Vehicle"]);
    assert!(!offers(&mut g, rally, TEAMWORK));
}

#[test]
fn a_creature_with_negative_power_is_never_offered() {
    let (mut g, rally, creatures) = game(
        "Test Rally",
        &["Test Wretch", "Test Helmsman", "Test Helmsman"],
    );
    g.pick(cast(rally, TEAMWORK));
    let tapped: Vec<_> = (creatures.iter())
        .map(|&slot| g.s.object(slot).is_tapped())
        .collect();
    assert_eq!(tapped, [false, true, true]);
}

/// See CR 118.3: a creature tapped for the spell's mana can't be tapped for its teamwork cost too.
#[test]
fn a_creature_pays_the_mana_or_the_teamwork_cost() {
    let (mut g, rally, _) = game("Test Green Rally", &["Test Druid"]);
    assert!(offers(&mut g, rally, Castings::NONE));
    assert!(!offers(&mut g, rally, TEAMWORK));

    let (mut g, rally, creatures) = game("Test Green Rally", &["Test Druid", "Test Bear"]);
    assert!(offers(&mut g, rally, TEAMWORK));
    g.pick(cast(rally, TEAMWORK));
    assert!(creatures.iter().all(|&slot| g.s.object(slot).is_tapped()));
}

/// A creature that convokes the spell can't be tapped for its teamwork cost too.
#[test]
fn a_creature_convokes_the_spell_or_pays_its_teamwork_cost() {
    let (mut g, rally, _) = game("Test Shared Rally", &["Test Bear"]);
    assert!(offers(&mut g, rally, Castings::NONE));
    assert!(!offers(&mut g, rally, TEAMWORK));

    let (mut g, rally, creatures) = game("Test Shared Rally", &["Test Bear", "Test Helmsman"]);
    assert!(offers(&mut g, rally, TEAMWORK));
    g.pick(cast(rally, TEAMWORK));
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice::at(0));
    }
    assert!(creatures.iter().all(|&slot| g.s.object(slot).is_tapped()));
}

/// Only a card that asks which creatures were tapped makes a tap past the power matter.
#[test]
fn a_tap_past_the_power_is_offered_where_a_card_triggers_on_it() {
    let (mut g, rally, creatures) = game("Test Rally", &["Test Bear", "Test Helmsman"]);
    g.pick(cast(rally, TEAMWORK));
    g.pick_object(creatures[0]);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert!(!g.s.object(creatures[1]).is_tapped());

    let mut g = Game::with(&WATCHED_CARDS, WATCHED_DECK, Profile::EXACT);
    let me = g.me;
    let bear = g.give(me, "Test Bear", Zone::Battlefield);
    let agents = [0; 2].map(|_| g.give(me, "Test Agent", Zone::Battlefield));
    let rally = g.give(me, "Test Rally", Zone::Hand);
    g.pick(cast(rally, TEAMWORK));
    g.pick_object(bear);
    assert_eq!(g.current().kind, DecisionKind::ChooseUpTo);
    g.pick(Opt::Object(agents[0]));
    // The last creature is alike, and may still be tapped or not.
    g.pick(Opt::Object(agents[1]));
    assert_eq!(g.s.stack().len(), 3, "each agent triggers above the spell");
    g.pass_both();
    g.pass_both();
    assert_eq!(life(&g), 22);
    g.pass_both();
    assert_eq!(life(&g), 28);
}
