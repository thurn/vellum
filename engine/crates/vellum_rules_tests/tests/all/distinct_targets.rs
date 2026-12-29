//! "Another target" among a spell's targets ([`TargetSpec::distinct`]). A spell may choose one
//! object for each of its target words ([CR 115.3]): "If the spell or ability uses the word
//! "target" in multiple places, the same object or player can be chosen once for each instance
//! of the word "target" (as long as it fits the targeting criteria)." The word "another"
//! forbids that, as targets are chosen, changed and chosen anew for a copy, while a spell that
//! loses one target still does what it says to the other ([CR 608.2b]): "If all its targets,
//! for every instance of the word "target," are now illegal, the spell or ability doesn't
//! resolve."
//!
//! [CR 115.3]: https://yawgatog.com/resources/magic-rules/#R1153
//! [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b

use vellum_card::effect::build::{creature, sequence, target, yours};
use vellum_card::{
    Ability, Amount, CardDef, Effect, Face, Filter, Modal, Mode, ModeCount, Objects, Purpose,
    SpecIx, StackEffect, TargetChange, TargetSpec, Types,
};

use super::LAND;
use super::cast::{Game, cast, index_of, object_index};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Decision, DecisionKind, Opt, Profile};

const fn card(name: &'static str, face: &'static Face) -> CardDef {
    CardDef {
        name,
        shape: vellum_card::definition::Shape::Single,
        faces: std::slice::from_ref(face),
        tokens: &[],
    }
}

const fn instant(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::INSTANT,
        abilities,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

const FIRST: Objects = Objects::Target(SpecIx::new(0));
const SECOND: Objects = Objects::Target(SpecIx::new(1));

/// Tap the first target and untap the second.
const TAP_THEN_UNTAP: Effect = sequence(&[Effect::Tap(FIRST), Effect::Untap(SECOND)]);

/// "Tap target creature. Untap another target creature."
static TAP_UNTAP: CardDef = card(
    "Test Distinct Tap Untap",
    &instant(&[Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::creature().distinct()])
        .effect(&TAP_THEN_UNTAP)]),
);

/// "Tap target creature. Untap another target creature you control."
static TAP_UNTAP_YOURS: CardDef = card(
    "Test Distinct Tap Untap Yours",
    &instant(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::permanent(Filter::All(&[creature(), yours()])).distinct(),
        ])
        .effect(&TAP_THEN_UNTAP)]),
);

/// "Choose one or both — • Tap target creature. • Tap target creature. Untap another target
/// creature."
static MODAL: CardDef = card(
    "Test Distinct Modal",
    &instant(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::range(1, 2),
        repeat: false,
        modes: &[
            Mode::new(&Effect::Tap(FIRST), &[TargetSpec::creature()]),
            Mode::new(
                &TAP_THEN_UNTAP,
                &[TargetSpec::creature(), TargetSpec::creature().distinct()],
            ),
        ],
        extra: None,
        shared: None,
        spree: false,
        escalate: vellum_card::ManaCost::NONE,
    })]),
);

/// "Return target creature to its owner's hand."
static BOUNCE: CardDef = card(
    "Test Distinct Bounce",
    &instant(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::ReturnToHand(target()))]),
);

/// "You may choose new targets for target spell."
static SWERVE: CardDef = card(
    "Test Distinct Swerve",
    &instant(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&Effect::OnStack(StackEffect::ChangeTargets {
            of: target(),
            how: TargetChange::ChooseNew,
        }))]),
);

/// "Copy target spell. You may choose new targets for the copy."
static FORK: CardDef = card(
    "Test Distinct Fork",
    &instant(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&Effect::CopySpell {
            spells: target(),
            count: Amount::Fixed(1),
            except: None,
            new_targets: true,
            controller: vellum_card::Players::You,
        })]),
);

/// "Tap up to two target creatures with different powers."
static TAP_DIFFERENT: CardDef = card(
    "Test Different Tap",
    &instant(&[Ability::spell()
        .target(
            &TargetSpec::up_to(2, vellum_card::TargetKind::Permanent, creature())
                .different(vellum_card::Quality::Power),
        )
        .effect(&Effect::Tap(target()))]),
);

const CREATURE: Face = Face {
    types: Types::CREATURE,
    power: Some(1),
    toughness: Some(1),
    has_mana_cost: true,
    ..Face::EMPTY
};

// Distinct cards, since the engine offers one of several identical objects as one choice.
static ONE: CardDef = card("Test Distinct One", &CREATURE);
static TWO: CardDef = card("Test Distinct Two", &CREATURE);
static THREE: CardDef = card("Test Distinct Three", &CREATURE);

static LARGE: CardDef = card(
    "Test Distinct Large",
    &Face {
        power: Some(2),
        ..CREATURE
    },
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &TAP_UNTAP,
    &TAP_UNTAP_YOURS,
    &MODAL,
    &BOUNCE,
    &SWERVE,
    &FORK,
    &ONE,
    &TWO,
    &THREE,
    &TAP_DIFFERENT,
    &LARGE,
]);

fn game() -> Game {
    let mut g = Game::with(
        &CARDS,
        &[
            (10, LAND.name),
            (1, TAP_UNTAP.name),
            (1, TAP_UNTAP_YOURS.name),
            (1, MODAL.name),
            (1, BOUNCE.name),
            (1, SWERVE.name),
            (1, FORK.name),
            (1, ONE.name),
            (1, TWO.name),
            (1, THREE.name),
            (1, TAP_DIFFERENT.name),
            (1, LARGE.name),
        ],
        Profile::EXACT,
    );
    let me = g.me;
    g.main(me);
    g
}

/// Puts `def` onto the battlefield under the opponent's control, or the starting player's
/// with `mine`.
fn creature_of(g: &mut Game, mine: bool, def: &CardDef) -> Slot {
    let player = if mine { g.me } else { g.them };
    let slot = g.give(player, def.name, Zone::Battlefield);
    g.current();
    slot
}

/// Whether the open decision offers object `slot`.
fn offers(d: &Decision, slot: Slot) -> bool {
    object_index(d, slot).is_some() || index_of(d, Opt::Object(slot)).is_some()
}

/// Answers the open decision with object `slot`.
fn answer(g: &mut Game, slot: Slot) {
    let d = g.current();
    let choice = object_index(&d, slot)
        .or_else(|| index_of(&d, Opt::Object(slot)))
        .unwrap_or_else(|| panic!("{slot} not offered in {d:?}"));
    g.choose(choice);
}

/// The objects the stack entry at `place` (from the bottom) targets, in order.
fn targets(g: &Game, place: usize) -> Vec<Option<Slot>> {
    g.s.stack()[place]
        .targets
        .as_slice()
        .iter()
        .map(|t| t.as_object().map(|r| r.slot))
        .collect()
}

#[test]
fn a_spell_whose_second_target_is_another_cant_be_cast_with_one_creature() {
    let mut g = game();
    creature_of(&mut g, false, &ONE);
    let spell = g.give(g.me, TAP_UNTAP.name, Zone::Hand);
    assert!(
        !g.offers_cast(spell),
        "one creature for two different targets"
    );
    creature_of(&mut g, false, &TWO);
    assert!(g.offers_cast(spell), "two creatures");
}

#[test]
fn the_second_target_is_never_the_first() {
    let mut g = game();
    let one = creature_of(&mut g, false, &ONE);
    let two = creature_of(&mut g, false, &TWO);
    let three = creature_of(&mut g, false, &THREE);
    let spell = g.give(g.me, TAP_UNTAP.name, Zone::Hand);
    g.pick(cast(spell));
    answer(&mut g, one);
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Target);
    assert!(!offers(&d, one), "already the first target");
    assert!(offers(&d, two) && offers(&d, three));
}

/// With two creatures, the second target is the one the first did not take, so it is chosen
/// without asking.
#[test]
fn with_two_creatures_the_second_target_is_the_other() {
    let mut g = game();
    let one = creature_of(&mut g, false, &ONE);
    let two = creature_of(&mut g, false, &TWO);
    g.s.board().set_tapped(two, true);
    let spell = g.give(g.me, TAP_UNTAP.name, Zone::Hand);
    g.pick(cast(spell));
    answer(&mut g, one);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(targets(&g, 0), [Some(one), Some(two)]);
    g.pass_both();
    assert!(g.s.object(one).is_tapped() && !g.s.object(two).is_tapped());
}

/// The first target's choices leave the second something to choose: "another target creature
/// you control" with one creature of yours rules that creature out of the first target.
#[test]
fn the_first_target_leaves_the_second_a_choice() {
    let mut g = game();
    let mine = creature_of(&mut g, true, &ONE);
    let theirs = creature_of(&mut g, false, &TWO);
    let spell = g.give(g.me, TAP_UNTAP_YOURS.name, Zone::Hand);
    assert!(g.offers_cast(spell));
    g.pick(cast(spell));
    // Only the opponent's creature is left for the first target, so neither is asked.
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(targets(&g, 0), [Some(theirs), Some(mine)]);
}

/// The first target bounced in response: the spell still untaps the second (see CR 608.2b).
#[test]
fn the_second_target_keeps_its_change_when_the_first_is_gone() {
    let mut g = game();
    let one = creature_of(&mut g, false, &ONE);
    let two = creature_of(&mut g, false, &TWO);
    let three = creature_of(&mut g, false, &THREE);
    g.s.board().set_tapped(two, true);
    let spell = g.give(g.me, TAP_UNTAP.name, Zone::Hand);
    let bounce = g.give(g.me, BOUNCE.name, Zone::Hand);
    g.pick(cast(spell));
    answer(&mut g, one);
    answer(&mut g, two);
    g.pick(cast(bounce));
    answer(&mut g, one);
    g.pass_both();
    assert_eq!(g.s.object(one).zone(), Zone::Hand);
    g.pass_both();
    assert!(
        !g.s.object(two).is_tapped(),
        "the second target is untapped"
    );
    assert!(!g.s.object(three).is_tapped());
}

/// "You may choose new targets": the first target may take the second's old target while the
/// second can still move (CR 115.7e), and the second target may not repeat the first.
#[test]
fn a_changed_target_never_becomes_the_other_target() {
    let mut g = game();
    let one = creature_of(&mut g, false, &ONE);
    let two = creature_of(&mut g, false, &TWO);
    let three = creature_of(&mut g, false, &THREE);
    let spell = g.give(g.me, TAP_UNTAP.name, Zone::Hand);
    let swerve = g.give(g.me, SWERVE.name, Zone::Hand);
    g.pick(cast(spell));
    answer(&mut g, one);
    answer(&mut g, two);
    // The only spell on the stack is its target, chosen without asking.
    g.pick(cast(swerve));
    g.pass_both();
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::Retarget);
    assert!(
        offers(&d, two),
        "may take the later target while it can still move"
    );
    assert!(offers(&d, three));
    g.choose(Choice(0)); // Keep the first target.
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::Retarget);
    assert!(!offers(&d, one), "the earlier target");
    answer(&mut g, three);
    assert_eq!(targets(&g, 0), [Some(one), Some(three)]);
}

/// A copy whose controller chooses new targets keeps them different.
#[test]
fn a_copy_with_new_targets_keeps_them_different() {
    let mut g = game();
    let one = creature_of(&mut g, false, &ONE);
    let two = creature_of(&mut g, false, &TWO);
    let three = creature_of(&mut g, false, &THREE);
    let spell = g.give(g.me, TAP_UNTAP.name, Zone::Hand);
    let fork = g.give(g.me, FORK.name, Zone::Hand);
    g.pick(cast(spell));
    answer(&mut g, one);
    answer(&mut g, two);
    g.pick(cast(fork));
    g.pass_both();
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::Retarget);
    assert!(!offers(&d, two), "the copy's later target");
    assert!(offers(&d, three));
    answer(&mut g, three);
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::Retarget);
    assert!(!offers(&d, three), "the copy's new first target");
    assert!(
        offers(&d, one),
        "the original's first target, which the copy left"
    );
}

/// One mode's "another target" says nothing of another mode's targets (see CR 700.2d).
#[test]
fn a_modes_distinct_target_ignores_another_modes_targets() {
    let mut g = game();
    let one = creature_of(&mut g, false, &ONE);
    let two = creature_of(&mut g, false, &TWO);
    let three = creature_of(&mut g, false, &THREE);
    let spell = g.give(g.me, MODAL.name, Zone::Hand);
    g.pick(cast(spell));
    for mode in 0..2 {
        let d = g.current();
        assert_eq!(d.kind, DecisionKind::Mode);
        let choice = index_of(&d, Opt::Number(mode)).expect("the mode is offered");
        g.choose(choice);
    }
    // The first mode's target, then the second mode's two.
    answer(&mut g, one);
    answer(&mut g, two);
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Target);
    assert!(offers(&d, one), "the first mode's target");
    assert!(!offers(&d, two), "the same mode's first target");
    assert!(offers(&d, three));
    answer(&mut g, one);
    assert_eq!(targets(&g, 0), [Some(one), Some(two), Some(one)]);
}

/// "With different powers" is part of what makes a target legal. A creature whose power an
/// earlier target has is not offered, and it is checked again as the spell resolves (see
/// CR 608.2b).
#[test]
fn targets_that_must_differ_are_checked_as_chosen_and_as_the_spell_resolves() {
    use crate::facade::state::CounterKind;

    let mut g = game();
    let one = creature_of(&mut g, false, &ONE);
    let two = creature_of(&mut g, false, &TWO);
    let large = creature_of(&mut g, false, &LARGE);
    let before = g.s;
    for grown in [false, true] {
        g.s = before;
        let spell = g.give(g.me, TAP_DIFFERENT.name, Zone::Hand);
        g.pick(cast(spell));
        let d = g.current();
        assert_eq!(d.kind, DecisionKind::TargetCount);
        g.pick(Opt::Number(2));
        answer(&mut g, one);
        // The other creature with power 1 is not offered, so the last target is not asked.
        assert_eq!(targets(&g, 0), [Some(one), Some(large)]);
        if grown {
            g.s.board()
                .set_counters(one, CounterKind::PlusOne, 1)
                .unwrap();
        }
        g.pass_both();
        let tapped = [one, two, large].map(|slot| g.s.object(slot).is_tapped());
        assert_eq!(tapped, [!grown, false, !grown], "grown: {grown}");
    }
}
