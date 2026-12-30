//! "If you would copy a spell one or more times, instead copy it that many times plus an additional
//! time. You may choose new targets for the additional copy.", on test-only cards: one extra copy
//! for each such effect ([CR 614.5]), none where nothing is copied or the opponent has the effect,
//! and a choice of targets for the extra copy alone where the rest keep theirs.
//!
//! [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145

use vellum_card::effect::build::{
    copy_spell_keeping_targets, copy_spell_times, gain_life, lose_life, this,
};
use vellum_card::{Amount, Effect, Players, Replacement, SpecIx, Trigger};

use super::cast::{Game, ISLAND, cast};
use crate::facade::card::{Ability, CardDef, Face, Purpose, TargetSpec, Types};
use crate::facade::filter::Filter;
use crate::facade::ids::Seat;
use crate::facade::state::Zone;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Large, Opt, Profile, Replay, Scratch, Step, apply,
    next,
};

/// An artifact with the replacement.
static STAFF: CardDef = vellum_card::card(
    "Test Copying Staff",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::replacing(&Replacement::copies_spell_again(
            Players::You,
        ))],
        ..Face::EMPTY
    }],
);

/// "Whenever you copy a spell, you gain 1 life."
static LISTENER: CardDef = vellum_card::card(
    "Test Copy Listener",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::triggered(&Trigger::copies(Players::You, Filter::Any))
                .effect(&gain_life(Players::You, 1)),
        ],
        ..Face::EMPTY
    }],
);

/// "Whenever you become the target of a spell or ability an opponent controls, you gain 10 life."
static WARDEN: CardDef = vellum_card::card(
    "Test Copy Warden",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::triggered(
            &Trigger::YOU_BECOME_TARGET_OF_SPELL_OR_ABILITY.whose(Players::EachOpponent),
        )
        .effect(&gain_life(Players::You, 10))],
        ..Face::EMPTY
    }],
);

/// "When you cast this spell, [copy it]. Target player loses 1 life." for {0}.
const fn copied(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::INSTANT,
        abilities,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

const TARGET_LOSES_ONE: Ability = Ability::spell()
    .target(&TargetSpec::player())
    .effect(&lose_life(Players::Target(SpecIx::new(0)), 1));

const COPY_NONE: Effect = copy_spell_times(this(), Amount::Fixed(0));
const COPY_TWICE: Effect = copy_spell_times(this(), Amount::Fixed(2));
const COPY_KEEPING: Effect = copy_spell_keeping_targets(this());

static NEVER: CardDef = vellum_card::card(
    "Test Copied Never",
    &[copied(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&COPY_NONE),
        TARGET_LOSES_ONE,
    ])],
);
static TWICE: CardDef = vellum_card::card(
    "Test Copied Twice",
    &[copied(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&COPY_TWICE),
        TARGET_LOSES_ONE,
    ])],
);
static KEEPING: CardDef = vellum_card::card(
    "Test Copied Keeping Targets",
    &[copied(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&COPY_KEEPING),
        TARGET_LOSES_ONE,
    ])],
);

static CARDS: CardTable = CardTable::new(&[
    &ISLAND, &STAFF, &LISTENER, &WARDEN, &NEVER, &TWICE, &KEEPING,
]);

const DECK: &Decklist = &[
    (40, "Test Island"),
    (3, STAFF.name),
    (1, LISTENER.name),
    (1, WARDEN.name),
    (2, NEVER.name),
    (2, TWICE.name),
    (2, KEEPING.name),
];

/// A game where I have `mine` Staffs and the opponent `theirs`, and I cast `spell` at them and
/// resolve its trigger as far as the first question.
fn cast_with(spell: &str, mine: u8, theirs: u8) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    for _ in 0..mine {
        g.give(me, STAFF.name, Zone::Battlefield);
    }
    for _ in 0..theirs {
        g.give(them, STAFF.name, Zone::Battlefield);
    }
    let spell = g.give(me, spell, Zone::Hand);
    g.pick(cast(spell));
    g.pick(Opt::Player(them));
    g.pass_both();
    g
}

/// Answers each question of a copy's target with the next of `aims`, all of which are asked.
fn aim_copies(g: &mut Game, aims: &[Seat]) {
    for &aim in aims {
        let d = g.current();
        assert_eq!((d.prompt.purpose, d.player), (Purpose::Retarget, g.me));
        g.pick(Opt::Player(aim));
    }
    let d = g.current();
    assert_ne!(d.prompt.purpose, Purpose::Retarget, "one question too many");
}

/// My life and the opponent's once the stack is empty.
fn settled(g: &mut Game) -> (i64, i64) {
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
    let life = |seat| i64::from(g.s.player(seat).life());
    (life(g.me), life(g.them))
}

#[test]
fn each_effect_adds_one_copy_to_the_whole_event() {
    for staffs in 0..=2_u8 {
        let mut g = cast_with(TWICE.name, staffs, 0);
        let (me, them) = (g.me, g.them);
        let mut aims = vec![them; usize::from(staffs) + 2];
        // The last copy gets a target of its own.
        aims[usize::from(staffs) + 1] = me;
        aim_copies(&mut g, &aims);
        assert_eq!(g.s.stack().len(), usize::from(staffs) + 3);
        assert_eq!(settled(&mut g), (19, 18 - i64::from(staffs)));
    }
}

#[test]
fn a_spell_copied_no_times_gets_no_extra_copy() {
    let mut g = cast_with(NEVER.name, 2, 0);
    assert_eq!(g.s.stack().len(), 1, "only the spell");
    assert_eq!(settled(&mut g), (20, 19));
}

#[test]
fn the_opponents_effect_adds_nothing_to_my_copies() {
    let mut g = cast_with(TWICE.name, 0, 1);
    let them = g.them;
    aim_copies(&mut g, &[them, them]);
    assert_eq!(g.s.stack().len(), 3);
}

#[test]
fn only_the_extra_copy_may_change_a_target_the_effect_keeps() {
    // Without the effect nothing is asked.
    let mut g = cast_with(KEEPING.name, 0, 0);
    aim_copies(&mut g, &[]);
    assert_eq!(settled(&mut g), (20, 18));

    // The extra copy goes on the stack first: the other keeps its target unasked.
    let mut g = cast_with(KEEPING.name, 1, 0);
    let (me, them) = (g.me, g.them);
    aim_copies(&mut g, &[me]);
    assert_eq!(g.s.stack().len(), 3);
    g.pass_both();
    assert_eq!(
        i64::from(g.s.player(them).life()),
        19,
        "the kept target first"
    );
    assert_eq!(settled(&mut g), (19, 18));

    // Or last, after the copy that keeps its target.
    let mut g = cast_with(KEEPING.name, 1, 0);
    aim_copies(&mut g, &[them, me]);
    g.pass_both();
    assert_eq!(i64::from(g.s.player(me).life()), 19, "the new target first");
    assert_eq!(settled(&mut g), (19, 18));

    // Two effects give two extra copies, and the third keeps its target.
    let mut g = cast_with(KEEPING.name, 2, 0);
    aim_copies(&mut g, &[me, me]);
    assert_eq!(settled(&mut g), (18, 18));
}

#[test]
fn whenever_you_copy_a_spell_triggers_for_the_extra_copy_too() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    g.give(me, STAFF.name, Zone::Battlefield);
    g.give(me, LISTENER.name, Zone::Battlefield);
    let spell = g.give(me, TWICE.name, Zone::Hand);
    g.pick(cast(spell));
    g.pick(Opt::Player(them));
    g.pass_both();
    aim_copies(&mut g, &[them, them, them]);
    // The three triggers are alike, so their order changes nothing.
    while g.current().kind == DecisionKind::TriggerOrder {
        g.choose(Choice(0));
    }
    // Three copies and the cast spell, which is no copy.
    assert_eq!(settled(&mut g), (23, 16));
}

/// In the large layout, alike copies may share one entry on the stack. Each makes its target
/// become the target of a spell all the same, so none does where something triggers on that.
#[test]
fn each_alike_copy_targets_a_player_apart_in_the_large_layout() {
    for (spell, staffs, copies) in [
        (TWICE.name, 0_u8, 2),
        (KEEPING.name, 1, 2),
        (TWICE.name, 2, 4),
    ] {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let (me, them) = (g.me, g.them);
        g.give(them, WARDEN.name, Zone::Battlefield);
        for _ in 0..staffs {
            g.give(me, STAFF.name, Zone::Battlefield);
        }
        let spell = g.give(me, spell, Zone::Hand);
        g.pick(cast(spell));
        g.pick(Opt::Player(them));
        let mut large = g.s.widen();
        let mut x = Scratch::<Large>::new();
        loop {
            match next(&mut large, &g.t, &mut x, &mut Replay) {
                Step::Decide(d) if d.kind == DecisionKind::Priority && large.stack().is_empty() => {
                    break;
                }
                // Passes, and keeps each copy's target.
                Step::Decide(_) => apply(&mut large, &g.t, &mut x, &mut Replay, Choice(0)),
                Step::Over(o) => panic!("the game ended: {o:?}"),
            }
        }
        assert_eq!(
            vellum_kernel::Number::to_i64(large.player(them).life()),
            20 + (1 + copies) * (10 - 1),
            "the spell and each of its {copies} copies"
        );
    }
}
