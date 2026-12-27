//! Copy effects with a duration (`Effect::BecomeCopy { duration, .. }`): restoring the
//! permanent's face to its latest remaining copy effect or its own card when a copy effect
//! ends, keeping counters, damage and non-copy effects (CR 611.2a, CR 613.1a, CR 707.2).

use vellum_card::effect::build::{become_copy, create_tokens, nth_target, you};
use vellum_card::{
    Ability, CardDef, Cost, CounterKind, Duration, Face, SourceBound, TargetSpec, Types,
};

use super::LAND;
use super::cast::{Game, object_index};
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Sink;
use crate::facade::state::{Flag, TurnStep, Zone};
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Profile};

macro_rules! creature {
    ($name:expr, $p:expr, $t:expr, $abilities:expr $(,)?) => {
        CardDef {
            name: $name,
            shape: vellum_card::definition::Shape::Single,
            faces: &[Face {
                types: Types::CREATURE,
                power: Some($p),
                toughness: Some($t),
                abilities: $abilities,
                has_mana_cost: true,
                ..Face::EMPTY
            }],
            tokens: &[],
        }
    };
}

const TWO_CREATURES: &[TargetSpec] = &[TargetSpec::creature(), TargetSpec::creature()];

static BASE: CardDef = creature!("Test Base", 1, 1, &[]);
static BEAR: CardDef = creature!("Test Bear", 3, 3, &[]);
static BEAST: CardDef = creature!("Test Beast", 4, 4, &[]);
static GIANT: CardDef = creature!("Test Giant", 5, 5, &[]);

/// "{T}: Target creature becomes a copy of target creature until end of turn."
static EOT_COPIER: CardDef = creature!(
    "Test Eot Copier",
    1,
    1,
    &[Ability::activated(Cost::TAP)
        .targeting(TWO_CREATURES)
        .effect(&const { become_copy(nth_target(0), nth_target(1), Duration::EndOfTurn) })],
);

/// "{T}: Target creature becomes a copy of target creature until your next turn."
static NEXT_TURN_COPIER: CardDef = creature!(
    "Test Next Turn Copier",
    1,
    1,
    &[Ability::activated(Cost::TAP)
        .targeting(TWO_CREATURES)
        .effect(&const { become_copy(nth_target(0), nth_target(1), Duration::UntilYourNextTurn) })],
);

/// "{T}: Target creature becomes a copy of target creature." (Indefinite.)
static INDEF_COPIER: CardDef = creature!(
    "Test Indef Copier",
    1,
    1,
    &[Ability::activated(Cost::TAP)
        .targeting(TWO_CREATURES)
        .effect(&const { become_copy(nth_target(0), nth_target(1), Duration::Indefinite) })],
);

/// "{T}: Target creature becomes a copy of target creature for as long as this creature remains
/// on the battlefield."
static BOUND_COPIER: CardDef = creature!(
    "Test Bound Copier",
    1,
    1,
    &[Ability::activated(Cost::TAP)
        .targeting(TWO_CREATURES)
        .effect(
            &const {
                become_copy(
                    nth_target(0),
                    nth_target(1),
                    Duration::WhileSource(SourceBound::REMAINS),
                )
            }
        )],
);

/// "{T}: Target creature becomes a copy of target creature until end of combat."
static COMBAT_COPIER: CardDef = creature!(
    "Test Combat Copier",
    1,
    1,
    &[Ability::activated(Cost::TAP)
        .targeting(TWO_CREATURES)
        .effect(&const { become_copy(nth_target(0), nth_target(1), Duration::EndOfCombat) })],
);

static SOLDIER_TOKEN: CardDef = creature!("Test Soldier", 1, 1, &[]);

/// "{T}: Create a 1/1 Test Soldier creature token."
static TOKEN_MAKER: CardDef = CardDef {
    name: "Test Token Maker",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::activated(Cost::TAP)
            .effect(&const { create_tokens(you(), &SOLDIER_TOKEN, 1) })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[&SOLDIER_TOKEN],
};

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BASE,
    &BEAR,
    &BEAST,
    &GIANT,
    &EOT_COPIER,
    &NEXT_TURN_COPIER,
    &INDEF_COPIER,
    &BOUND_COPIER,
    &COMBAT_COPIER,
    &TOKEN_MAKER,
]);

fn game() -> Game {
    Game::with(
        &CARDS,
        &[
            (17, LAND.name),
            (2, BASE.name),
            (2, BEAR.name),
            (2, BEAST.name),
            (2, GIANT.name),
            (2, EOT_COPIER.name),
            (2, NEXT_TURN_COPIER.name),
            (1, INDEF_COPIER.name),
            (1, BOUND_COPIER.name),
            (1, COMBAT_COPIER.name),
            (1, TOKEN_MAKER.name),
        ],
        Profile::EXACT,
    )
}

fn activate_copy(g: &mut Game, player: Seat, source: Slot, target_copy: Slot, target_of: Slot) {
    let d = g.decide();
    let name = g.s.definition_name(&g.t, source).to_owned();
    let choice = (0..d.len())
        .map(|i| Choice(i as u16))
        .find(|&c| {
            matches!(d.candidates.option(c), Some(Opt::Activate { slot, .. })
                if slot == source || g.s.definition_name(&g.t, slot) == name)
        })
        .unwrap_or_else(|| panic!("{name} offers no activation in {d:?}"));
    g.choose(choice);
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Target);
    g.choose(object_index(&d, target_copy).expect("target_copy offered"));
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Target);
    g.choose(object_index(&d, target_of).expect("target_of offered"));
    g.pass_both();
    assert!(g.s.stack().is_empty());
    assert_eq!(g.s.turn().active(), player);
}

/// Passes until `active`'s `step` with priority and an empty stack.
fn advance_to_step(g: &mut Game, active: Seat, step: TurnStep) {
    loop {
        let d = g.decide();
        if g.s.turn().active() == active
            && g.s.turn().step() == step
            && g.s.stack().is_empty()
            && d.kind == DecisionKind::Priority
        {
            return;
        }
        if d.kind == DecisionKind::Priority {
            g.pick(Opt::Pass);
        } else {
            g.choose(Choice(0));
        }
    }
}

fn check(g: &Game) {
    g.s.check_invariants(&g.t).expect("kernel invariants hold");
}

#[test]
fn copy_until_end_of_turn_ends_at_cleanup_and_keeps_counters() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.main(me);
    let base = g.give(me, BASE.name, Zone::Battlefield);
    let beast = g.give(them, BEAST.name, Zone::Battlefield);
    let copier = g.give(me, EOT_COPIER.name, Zone::Battlefield);
    let base_ref = g.s.current(g.s.object_ref(base)).unwrap();
    g.s.add_counters(base_ref, CounterKind::PlusOne, 2, true)
        .unwrap();
    g.decide();

    activate_copy(&mut g, me, copier, base, beast);
    check(&g);
    assert!(g.s.object(base).flags().has(Flag::Copy));
    assert!(g.s.really(base).is_some());
    assert_eq!(g.s.power(&g.t, base), 6);
    assert_eq!(g.s.toughness(&g.t, base), 6);

    // Cleanup ends the copy effect; the permanent returns to Base and keeps its counters.
    advance_to_step(&mut g, them, TurnStep::PrecombatMain);
    check(&g);
    assert!(!g.s.object(base).flags().has(Flag::Copy));
    assert_eq!(g.s.really(base), None);
    assert_eq!(g.s.definition_name(&g.t, base), BASE.name);
    assert_eq!(g.s.power(&g.t, base), 3);
    assert_eq!(g.s.toughness(&g.t, base), 3);
    assert_eq!(g.s.counters_of(base, CounterKind::PlusOne), 2);
}

#[test]
fn copy_ending_mid_turn_keeps_counters_and_marked_damage() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.main(me);
    let turn = g.s.turn().number();
    let base = g.give(me, BASE.name, Zone::Battlefield);
    let beast = g.give(them, BEAST.name, Zone::Battlefield);
    let copier = g.give(me, COMBAT_COPIER.name, Zone::Battlefield);
    // Keep an untapped activated ability so auto-pass stops in this turn's postcombat main.
    let _hold = g.give(me, EOT_COPIER.name, Zone::Battlefield);
    let base_ref = g.s.current(g.s.object_ref(base)).unwrap();
    g.s.add_counters(base_ref, CounterKind::PlusOne, 1, true)
        .unwrap();
    g.decide();
    let copier_ref = g.s.object_ref(copier);
    let base_perm = g.s.permanent_at(base).unwrap();
    g.s.mark_damage(copier_ref, base_perm, 1, false).unwrap();
    g.decide();

    advance_to_step(&mut g, me, TurnStep::BeginningOfCombat);
    activate_copy(&mut g, me, copier, base, beast);
    check(&g);
    assert_eq!(g.s.power(&g.t, base), 5);
    assert_eq!(g.s.object(base).damage(), 1);

    // End of combat expires the copy while still on the same turn: counters and damage stay.
    advance_to_step(&mut g, me, TurnStep::PostcombatMain);
    assert_eq!(g.s.turn().number(), turn);
    check(&g);
    assert!(!g.s.object(base).flags().has(Flag::Copy));
    assert_eq!(g.s.really(base), None);
    assert_eq!(g.s.definition_name(&g.t, base), BASE.name);
    assert_eq!(g.s.power(&g.t, base), 2);
    assert_eq!(g.s.toughness(&g.t, base), 2);
    assert_eq!(g.s.counters_of(base, CounterKind::PlusOne), 1);
    assert_eq!(g.s.object(base).damage(), 1);
}

#[test]
fn two_copy_effects_later_ends_first_and_earlier_copy_shows_again() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.main(me);
    let base = g.give(me, BASE.name, Zone::Battlefield);
    let bear = g.give(them, BEAR.name, Zone::Battlefield);
    let giant = g.give(them, GIANT.name, Zone::Battlefield);
    let next_copier = g.give(me, NEXT_TURN_COPIER.name, Zone::Battlefield);
    let eot_copier = g.give(me, EOT_COPIER.name, Zone::Battlefield);

    // Earlier copy: Base becomes a 3/3 Bear until P0's next turn.
    activate_copy(&mut g, me, next_copier, base, bear);
    check(&g);
    assert_eq!(g.s.power(&g.t, base), 3);
    assert_eq!(g.s.copiable(base).name(&g.t), BEAR.name);

    // Later copy: Base becomes a 5/5 Giant until end of turn.
    activate_copy(&mut g, me, eot_copier, base, giant);
    check(&g);
    assert_eq!(g.s.power(&g.t, base), 5);
    assert_eq!(g.s.copiable(base).name(&g.t), GIANT.name);

    // Opponent's turn: the EndOfTurn copy ended; the earlier Bear copy shows again.
    advance_to_step(&mut g, them, TurnStep::PrecombatMain);
    check(&g);
    assert!(g.s.object(base).flags().has(Flag::Copy));
    assert!(g.s.really(base).is_some());
    assert_eq!(g.s.copiable(base).name(&g.t), BEAR.name);
    assert_eq!(g.s.power(&g.t, base), 3);

    // Controller's next turn: the earlier copy ends too; Base is restored.
    advance_to_step(&mut g, me, TurnStep::PrecombatMain);
    check(&g);
    assert!(!g.s.object(base).flags().has(Flag::Copy));
    assert_eq!(g.s.really(base), None);
    assert_eq!(g.s.copiable(base).name(&g.t), BASE.name);
    assert_eq!(g.s.power(&g.t, base), 1);
}

#[test]
fn indefinite_copy_replaces_earlier_temporary_copy() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.main(me);
    let base = g.give(me, BASE.name, Zone::Battlefield);
    let bear = g.give(them, BEAR.name, Zone::Battlefield);
    let giant = g.give(them, GIANT.name, Zone::Battlefield);
    let eot_copier = g.give(me, EOT_COPIER.name, Zone::Battlefield);
    let indef_copier = g.give(me, INDEF_COPIER.name, Zone::Battlefield);

    activate_copy(&mut g, me, eot_copier, base, bear);
    activate_copy(&mut g, me, indef_copier, base, giant);
    check(&g);
    assert_eq!(g.s.power(&g.t, base), 5);

    advance_to_step(&mut g, them, TurnStep::PrecombatMain);
    check(&g);
    assert!(g.s.object(base).flags().has(Flag::Copy));
    assert_eq!(g.s.copiable(base).name(&g.t), GIANT.name);
    assert_eq!(g.s.power(&g.t, base), 5);
}

#[test]
fn source_bound_copy_ends_when_source_leaves_battlefield() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.main(me);
    let base = g.give(me, BASE.name, Zone::Battlefield);
    let beast = g.give(them, BEAST.name, Zone::Battlefield);
    let copier = g.give(me, BOUND_COPIER.name, Zone::Battlefield);

    activate_copy(&mut g, me, copier, base, beast);
    check(&g);
    assert_eq!(g.s.power(&g.t, base), 4);
    assert_eq!(g.s.copiable(base).name(&g.t), BEAST.name);

    // Moving the source off the battlefield ends the copy effect immediately.
    g.s.move_object(&mut Sink::off(), copier, Zone::Graveyard, Place::Top)
        .unwrap();
    g.decide();
    check(&g);
    assert!(!g.s.object(base).flags().has(Flag::Copy));
    assert_eq!(g.s.really(base), None);
    assert_eq!(g.s.copiable(base).name(&g.t), BASE.name);
    assert_eq!(g.s.power(&g.t, base), 1);
}

#[test]
fn token_temporarily_copying_restores_its_original_token_face() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.main(me);
    let maker = g.give(me, TOKEN_MAKER.name, Zone::Battlefield);
    let beast = g.give(them, BEAST.name, Zone::Battlefield);
    let copier = g.give(me, EOT_COPIER.name, Zone::Battlefield);

    // Create the 1/1 Soldier token.
    let d = g.decide();
    let choice = (0..d.len())
        .map(|i| Choice(i as u16))
        .find(|&c| matches!(d.candidates.option(c), Some(Opt::Activate { slot, .. }) if slot == maker))
        .expect("token maker activates");
    g.choose(choice);
    g.pass_both();
    let token =
        g.s.battlefield()
            .iter()
            .copied()
            .find(|&slot| g.s.object(slot).is_token())
            .expect("token on battlefield");

    activate_copy(&mut g, me, copier, token, beast);
    check(&g);
    assert!(g.s.object(token).is_token());
    assert!(g.s.object(token).flags().has(Flag::Copy));
    assert_eq!(g.s.power(&g.t, token), 4);
    assert_eq!(g.s.copiable(token).name(&g.t), BEAST.name);

    advance_to_step(&mut g, them, TurnStep::PrecombatMain);
    check(&g);
    assert!(!g.s.object(token).flags().has(Flag::Copy));
    assert_eq!(g.s.really(token), None);
    assert_eq!(g.s.copiable(token).name(&g.t), SOLDIER_TOKEN.name);
    assert_eq!(g.s.power(&g.t, token), 1);
}

#[test]
fn choose_source_copies_hexproof_opponent_creature_and_surviving_targets() {
    use vellum_card::effect::build::{choose, permanents, sequence, target};
    use vellum_card::{Keywords, Objects, Players, Prompt, Purpose, TargetKind};

    static HEXPROOF_GIANT: CardDef = CardDef {
        name: "Test Hexproof Giant",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::CREATURE,
            power: Some(5),
            toughness: Some(5),
            keywords: Keywords::HEXPROOF,
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };
    static RUSH: CardDef = CardDef {
        name: "Test Choose Copy Rush",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::INSTANT,
            abilities: &[Ability::spell()
                .target(&TargetSpec::up_to(
                    u8::MAX,
                    TargetKind::Permanent,
                    vellum_card::phrases::creature_you_control(),
                ))
                .effect(&sequence(&[
                    choose(
                        you(),
                        permanents(vellum_card::effect::build::creature()),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    become_copy(target(), Objects::Those, Duration::EndOfTurn),
                ]))],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };
    static RUSH_CARDS: CardTable = CardTable::new(&[&LAND, &BASE, &BEAR, &HEXPROOF_GIANT, &RUSH]);

    let mut g = Game::with(
        &RUSH_CARDS,
        &[
            (17, LAND.name),
            (2, BASE.name),
            (2, BEAR.name),
            (1, HEXPROOF_GIANT.name),
            (2, RUSH.name),
        ],
        Profile::EXACT,
    );
    let (me, them) = (g.me, g.them);
    g.main(me);
    let first = g.give(me, BASE.name, Zone::Battlefield);
    let second = g.give(me, BEAR.name, Zone::Battlefield);
    let hexproof = g.give(them, HEXPROOF_GIANT.name, Zone::Battlefield);
    let rush = g.give(me, RUSH.name, Zone::Hand);

    // Zero targets: resolves cleanly, still chooses a creature, nothing becomes a copy.
    g.pick(Opt::Cast {
        slot: rush,
        face: vellum_card::FaceIx::FRONT,
        costs: vellum_card::Castings::NONE,
    });
    assert_eq!(g.current().kind, DecisionKind::TargetCount);
    g.pick(Opt::Number(0));
    g.pass_both();
    if g.current().kind == DecisionKind::ChooseObject {
        g.pick_object(hexproof);
    }
    check(&g);
    assert_eq!(g.s.power(&g.t, first), 1);
    assert_eq!(g.s.power(&g.t, second), 3);

    // Two targets, one dies before resolution, choose opponent's hexproof creature.
    let rush2 = g.give(me, RUSH.name, Zone::Hand);
    g.pick(Opt::Cast {
        slot: rush2,
        face: vellum_card::FaceIx::FRONT,
        costs: vellum_card::Castings::NONE,
    });
    assert_eq!(g.current().kind, DecisionKind::TargetCount);
    g.pick(Opt::Number(2));
    while g.current().kind == DecisionKind::Target {
        g.choose(Choice(0));
    }
    g.s.move_object(&mut Sink::off(), second, Zone::Graveyard, Place::Top)
        .unwrap();
    g.pass_both();
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::ChooseObject);
    g.choose(object_index(&d, hexproof).expect("hexproof creature offered"));
    check(&g);
    assert_eq!(g.s.power(&g.t, first), 5);
    assert_eq!(g.s.copiable(first).name(&g.t), HEXPROOF_GIANT.name);
    assert!(g.s.keywords(&g.t, first).contains(Keywords::HEXPROOF));

    // At the next turn, the copy effect has ended.
    advance_to_step(&mut g, them, TurnStep::PrecombatMain);
    check(&g);
    assert_eq!(g.s.power(&g.t, first), 1);
    assert_eq!(g.s.copiable(first).name(&g.t), BASE.name);
    let _ = Players::You;
}
