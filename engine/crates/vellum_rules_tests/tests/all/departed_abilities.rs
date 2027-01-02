//! Countering two activated abilities of one permanent while a copy trigger waits for each.
//! Each trigger must copy the ability it triggered on (see CR 113.7a), not the last ability of
//! that source to leave the stack.

use vellum_card::definition::Shape;
use vellum_card::effect::build::{copy_spell_keeping_targets, target};
use vellum_card::{
    Ability, CardDef, Cost, Effect, Face, Objects, Players, TargetSpec, Trigger, Types,
};

use crate::facade::ids::LargeSlot;
use crate::facade::replacement::event::Sink;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, GameTable, Large, Opt, Replay, Scratch, State, apply,
};
use vellum_kernel::state::AbilityTarget;

use super::LAND;
use super::stacks::{large_game_of, put_token_stack_on_battlefield, refresh_and_decide};

static TAPPER: CardDef = CardDef {
    name: "Test Twin Tapper",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        abilities: &[Ability::activated(Cost::NONE)
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target()))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

const COPIES_ACTIVATION: Trigger = Trigger::activates(Players::You);

static WATCHER: CardDef = CardDef {
    name: "Test Activation Copier",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        has_mana_cost: true,
        abilities: &[Ability::triggered(&COPIES_ACTIVATION)
            .effect(&copy_spell_keeping_targets(Objects::TriggeredOn))],
        ..Face::EMPTY
    }],
    tokens: &[],
};

static ALPHA: CardDef = CardDef {
    name: "Test Alpha",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        has_mana_cost: true,
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
    tokens: &[],
};

static BETA: CardDef = CardDef {
    name: "Test Beta",
    shape: Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        has_mana_cost: true,
        power: Some(2),
        toughness: Some(2),
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &TAPPER, &WATCHER, &ALPHA, &BETA]);

const DECK: &Decklist = &[
    (48, "Test Land"),
    (4, "Test Twin Tapper"),
    (4, "Test Activation Copier"),
    (2, "Test Alpha"),
    (2, "Test Beta"),
];

fn activate_targeting(
    t: &GameTable,
    s: &mut State<Large>,
    x: &mut Scratch<Large>,
    tapper: LargeSlot,
    aim: LargeSlot,
) {
    let d = refresh_and_decide(t, s);
    assert_eq!(d.kind, DecisionKind::Priority);
    let act = (0..d.len())
        .find(|&i| {
            matches!(
                d.candidates.option(Choice::at(i)),
                Some(Opt::Activate { slot, .. }) if slot == tapper
            )
        })
        .expect("Tapper activation option");
    apply(s, t, x, &mut Replay, Choice::at(act));
    let d = refresh_and_decide(t, s);
    assert_eq!(d.kind, DecisionKind::Target);
    let target_pos = (0..d.len())
        .find(|&i| d.candidates.object(Choice::at(i)) == Some(aim))
        .expect("target creature option");
    apply(s, t, x, &mut Replay, Choice::at(target_pos));
    // Let state-based actions put the copy trigger onto the stack above the ability.
    let _ = refresh_and_decide(t, s);
}

#[test]
fn two_countered_abilities_of_one_permanent_each_copy_themselves() {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let mut x = Scratch::new();
    let mut sink = Sink::default();

    let me = refresh_and_decide(&t, &mut s).player;
    let them = s.next_player(me);
    let tapper = put_token_stack_on_battlefield(&t, &mut s, me, &TAPPER, 1);
    put_token_stack_on_battlefield(&t, &mut s, me, &WATCHER, 1);
    let alpha = put_token_stack_on_battlefield(&t, &mut s, them, &ALPHA, 1);
    let beta = put_token_stack_on_battlefield(&t, &mut s, them, &BETA, 1);

    // Activate Tapper targeting Alpha; its copy trigger goes on top (stack: [ab0, trig0]).
    activate_targeting(&t, &mut s, &mut x, tapper, alpha);
    assert_eq!(s.stack().len(), 2);

    // Activate Tapper targeting Beta while trig0 is still on the stack
    // (stack: [ab0, trig0, ab1, trig1]).
    activate_targeting(&t, &mut s, &mut x, tapper, beta);
    assert_eq!(s.stack().len(), 4);

    // Counter both abilities before either copy trigger resolves.
    s.take_ability_off_stack(&mut sink, 0).unwrap();
    assert_eq!(s.stack().len(), 3); // [trig0, ab1, trig1]
    s.take_ability_off_stack(&mut sink, 1).unwrap();
    assert_eq!(s.stack().len(), 2); // [trig0, trig1]

    // Both triggers must still point to Gone and each must find its own departed ability.
    let trig0_info = s.stack()[0].info().copied().unwrap();
    let trig1_info = s.stack()[1].info().copied().unwrap();
    assert_eq!(trig0_info.stack_entry(), Some(AbilityTarget::Gone));
    assert_eq!(trig1_info.stack_entry(), Some(AbilityTarget::Gone));

    let dep0 = s.departed_ability(trig0_info).expect("departed ability 0");
    let dep1 = s.departed_ability(trig1_info).expect("departed ability 1");
    assert_eq!(
        dep0.entry.targets[0].as_object().map(|r| r.slot),
        Some(alpha)
    );
    assert_eq!(
        dep1.entry.targets[0].as_object().map(|r| r.slot),
        Some(beta)
    );

    // Resolve both triggers and both copies: Alpha and Beta must both be tapped.
    while !s.stack().is_empty() {
        let d = refresh_and_decide(&t, &mut s);
        assert_eq!(d.kind, DecisionKind::Priority);
        let pass = (0..d.len())
            .find(|&i| matches!(d.candidates.option(Choice::at(i)), Some(Opt::Pass)))
            .expect("pass");
        apply(&mut s, &t, &mut x, &mut Replay, Choice::at(pass));
    }
    assert!(
        s.object(alpha).is_tapped(),
        "Alpha should be tapped by copy 0"
    );
    assert!(
        s.object(beta).is_tapped(),
        "Beta should be tapped by copy 1"
    );
}
