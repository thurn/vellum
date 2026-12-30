//! "While an opponent is choosing targets as part of casting a spell they control or activating an
//! ability they control, that player must choose at least one Flagbearer on the battlefield if
//! able" ([`Governed::MustTarget`], CR 601.2c): one such target among all of those announced, and
//! none where no legal choice has one.

use vellum_card::effect::build::{destroy, sequence, target};
use vellum_card::{
    Ability, Amount, CardDef, Cost, Effect, Face, Filter, Governed, Keywords, Modal, Mode,
    ObjectAbility, Objects, Players, RuleChange, SpecIx, StackEffect, Stat, Subtype, Subtypes,
    TargetChange, TargetKind, TargetSpec, Trigger, Types, When,
};

use super::LAND;
use super::cast::{Game, cast, index_of, object_index};
use crate::facade::ids::{Seat, Slot};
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

const ANY_CREATURE: TargetSpec =
    TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE));
const ANY_ARTIFACT: TargetSpec =
    TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT));

const CREATURE: Face = Face {
    types: Types::CREATURE,
    power: Some(1),
    toughness: Some(5),
    has_mana_cost: true,
    ..Face::EMPTY
};
const BEARER: Face = Face {
    subtypes: vellum_card::SubtypeWords::new(Subtypes::of(&[Subtype::Flagbearer])),
    ..CREATURE
};

const REQUIRES: RuleChange = RuleChange {
    players: Players::EachOpponent,
    what: Governed::MustTarget(Objects::All {
        zone: vellum_card::Zone::Battlefield,
        filter: Filter::Subtype(Subtype::Flagbearer),
    }),
    when: When::AsUsual,
};

/// Two creatures that ask for a Flagbearer and are one, told apart by name.
static FLAG: CardDef = card(
    "Test Flag",
    &Face {
        abilities: &[Ability::rule_change(&REQUIRES)],
        ..BEARER
    },
);
static BANNER: CardDef = card(
    "Test Banner",
    &Face {
        abilities: &[Ability::rule_change(&REQUIRES)],
        ..BEARER
    },
);
/// One that asks for a Flagbearer and can't be an opponent's target.
static HIDDEN: CardDef = card(
    "Test Hidden Flag",
    &Face {
        keywords: Keywords::HEXPROOF,
        abilities: &[Ability::rule_change(&REQUIRES)],
        ..BEARER
    },
);
const SMALL: Face = Face {
    toughness: Some(1),
    ..CREATURE
};
static LITTLE: CardDef = card("Test Little", &SMALL);
static TINY: CardDef = card("Test Tiny", &SMALL);
static PLAIN: CardDef = card("Test Unflagged", &CREATURE);
static OTHER: CardDef = card("Test Other Unflagged", &CREATURE);

static KILL: CardDef = card(
    "Test Flag Kill",
    &instant(&[Ability::spell()
        .target(&ANY_CREATURE)
        .effect(&destroy(target()))]),
);
/// "Destroy up to two target creatures."
static UP_TO_TWO: CardDef = card(
    "Test Flag Up To Two",
    &instant(&[Ability::spell()
        .target(&TargetSpec {
            count: 2,
            optional: true,
            ..ANY_CREATURE
        })
        .effect(&destroy(target()))]),
);
/// "Destroy up to two target creatures with total toughness 5 or less."
static WITHIN: CardDef = card(
    "Test Flag Within",
    &instant(&[Ability::spell()
        .target(
            &TargetSpec {
                count: 2,
                optional: true,
                ..ANY_CREATURE
            }
            .total_at_most(Stat::Toughness, &Amount::Fixed(5)),
        )
        .effect(&destroy(target()))]),
);
/// "Destroy two target creatures."
static TWO: CardDef = card(
    "Test Flag Two",
    &instant(&[Ability::spell()
        .target(&TargetSpec {
            count: 2,
            ..ANY_CREATURE
        })
        .effect(&destroy(target()))]),
);
/// "Destroy target creature. Destroy target creature."
static TWICE: CardDef = card(
    "Test Flag Twice",
    &instant(&[Ability::spell()
        .targeting(&[ANY_CREATURE, ANY_CREATURE])
        .effect(&sequence(&[
            destroy(Objects::Target(SpecIx::new(0))),
            destroy(Objects::Target(SpecIx::new(1))),
        ]))]),
);
/// "Destroy target creature. Destroy target artifact." Only the first can be a Flagbearer.
static MIXED: CardDef = card(
    "Test Flag Mixed",
    &instant(&[Ability::spell()
        .targeting(&[ANY_CREATURE, ANY_ARTIFACT])
        .effect(&sequence(&[
            destroy(Objects::Target(SpecIx::new(0))),
            destroy(Objects::Target(SpecIx::new(1))),
        ]))]),
);
/// "Choose target player. Destroy target creature that player controls."
static THEIRS: CardDef = card(
    "Test Flag Theirs",
    &instant(&[Ability::spell()
        .targeting(&[TargetSpec::player(), ANY_CREATURE.controlled_by_target(0)])
        .effect(&destroy(Objects::Target(SpecIx::new(1))))]),
);
/// "Choose one — destroy target artifact; or destroy target creature."
static MODAL: CardDef = card(
    "Test Flag Modal",
    &instant(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&destroy(target()), &[ANY_ARTIFACT]),
        Mode::new(&destroy(target()), &[ANY_CREATURE]),
    ]))]),
);
/// "You may choose new targets for target spell."
static SWERVE: CardDef = card(
    "Test Flag Swerve",
    &instant(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&Effect::OnStack(StackEffect::ChangeTargets {
            of: target(),
            how: TargetChange::ChooseNew,
        }))]),
);
/// "{0}: Tap target creature. When this enters, tap target creature."
static TAPPER: CardDef = card(
    "Test Flag Tapper",
    &Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::NONE)
                .target(&ANY_CREATURE)
                .effect(&Effect::Tap(target())),
            Ability::triggered(&Trigger::ENTERS)
                .target(&ANY_CREATURE)
                .effect(&Effect::Tap(target())),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    },
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &FLAG, &BANNER, &HIDDEN, &PLAIN, &OTHER, &KILL, &UP_TO_TWO, &TWO, &TWICE, &MIXED,
    &THEIRS, &MODAL, &SWERVE, &TAPPER, &WITHIN, &LITTLE, &TINY,
]);

fn game() -> Game {
    let mut deck = vec![(9, LAND.name)];
    deck.extend(CARDS_IN_DECK.iter().map(|card| (1, card.name)));
    let mut g = Game::with(&CARDS, &deck, Profile::EXACT);
    let me = g.me;
    g.main(me);
    g
}

const CARDS_IN_DECK: [&CardDef; 17] = [
    &FLAG, &BANNER, &HIDDEN, &PLAIN, &OTHER, &KILL, &UP_TO_TWO, &TWO, &TWICE, &MIXED, &THEIRS,
    &MODAL, &SWERVE, &TAPPER, &WITHIN, &LITTLE, &TINY,
];

/// Puts a `def` onto the battlefield under `player`'s control.
fn put(g: &mut Game, player: Seat, def: &CardDef) -> Slot {
    let slot = g.give(player, def.name, Zone::Battlefield);
    g.current();
    slot
}

/// `player` begins to cast a `def` from their hand.
fn begin(g: &mut Game, player: Seat, def: &CardDef) -> Slot {
    let spell = g.give(player, def.name, Zone::Hand);
    g.pick(cast(spell));
    spell
}

fn offers(d: &Decision, slot: Slot) -> bool {
    object_index(d, slot).is_some() || index_of(d, Opt::Object(slot)).is_some()
}

/// Which of the creatures `among` the open question for a target offers. The engine answers a
/// question with one legal choice itself, and then it is the target just chosen.
fn offered(g: &mut Game, among: &[Slot]) -> Vec<Slot> {
    let d = g.current();
    let chosen = chosen(g).last().copied().flatten();
    (among.iter().copied())
        .filter(|&slot| match d.kind {
            DecisionKind::Target => offers(&d, slot),
            _ => chosen == Some(slot),
        })
        .collect()
}

/// The objects that the spell or ability on top of the stack targets, in order.
fn chosen(g: &Game) -> Vec<Option<Slot>> {
    let top = g.s.stack().last().expect("a spell or ability on the stack");
    (top.targets.as_slice().iter())
        .map(|target| target.as_object().map(|object| object.slot))
        .collect()
}

fn numbers(g: &mut Game) -> usize {
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::TargetCount, "{d:?}");
    d.len()
}

#[test]
fn a_spell_an_opponent_casts_targets_a_flagbearer() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let all = [
        put(&mut g, them, &FLAG),
        put(&mut g, them, &PLAIN),
        put(&mut g, me, &OTHER),
    ];
    begin(&mut g, me, &KILL);
    assert_eq!(offered(&mut g, &all), all[..1]);
}

#[test]
fn its_controller_may_target_anything() {
    let mut g = game();
    let me = g.me;
    let all = [put(&mut g, me, &FLAG), put(&mut g, me, &PLAIN)];
    begin(&mut g, me, &KILL);
    assert_eq!(offered(&mut g, &all), all);
}

#[test]
fn any_players_flagbearer_will_do() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let all = [
        put(&mut g, them, &FLAG),
        put(&mut g, me, &BANNER),
        put(&mut g, them, &PLAIN),
    ];
    begin(&mut g, me, &KILL);
    assert_eq!(offered(&mut g, &all), all[..2]);
}

#[test]
fn an_activated_ability_must_and_a_triggered_ability_need_not() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let all = [put(&mut g, them, &FLAG), put(&mut g, them, &PLAIN)];
    let tapper = begin(&mut g, me, &TAPPER);
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::Target);
    assert_eq!(offered(&mut g, &all), all, "the triggered ability");
    g.pick_object(all[1]);
    g.pass_both();
    g.pick(Opt::Activate {
        slot: tapper,
        ability: ObjectAbility::own(0),
    });
    assert_eq!(offered(&mut g, &all), all[..1], "the activated ability");
}

#[test]
fn a_hexproof_flagbearer_is_not_required() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let all = [put(&mut g, them, &HIDDEN), put(&mut g, them, &PLAIN)];
    begin(&mut g, me, &KILL);
    assert_eq!(offered(&mut g, &all), all[1..]);
}

#[test]
fn one_of_two_targets_of_one_word_is_enough() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let all = [
        put(&mut g, them, &FLAG),
        put(&mut g, them, &PLAIN),
        put(&mut g, them, &OTHER),
    ];
    begin(&mut g, me, &TWO);
    assert_eq!(offered(&mut g, &all), all, "the first is free");
    g.pick_object(all[1]);
    assert_eq!(offered(&mut g, &all), all[..1], "and the last is not");
}

#[test]
fn once_one_is_chosen_the_rest_are_free() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let all = [
        put(&mut g, them, &FLAG),
        put(&mut g, them, &BANNER),
        put(&mut g, them, &PLAIN),
    ];
    begin(&mut g, me, &TWICE);
    assert_eq!(offered(&mut g, &all), all);
    g.pick_object(all[0]);
    // Two permanents ask for a Flagbearer, and one Flagbearer answers both.
    assert_eq!(offered(&mut g, &all), all);
}

#[test]
fn the_only_slot_that_takes_a_creature_takes_the_flagbearer() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let all = [put(&mut g, them, &FLAG), put(&mut g, them, &PLAIN)];
    let artifact = put(&mut g, them, &TAPPER);
    begin(&mut g, me, &MIXED);
    assert_eq!(chosen(&g), [Some(all[0]), Some(artifact)]);
}

#[test]
fn up_to_two_targets_include_one() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    put(&mut g, them, &PLAIN);
    put(&mut g, them, &OTHER);
    begin(&mut g, me, &UP_TO_TWO);
    assert_eq!(numbers(&mut g), 3, "none, one or two");

    let mut g = game();
    let (me, them) = (g.me, g.them);
    let all = [put(&mut g, them, &FLAG), put(&mut g, them, &PLAIN)];
    begin(&mut g, me, &UP_TO_TWO);
    assert_eq!(numbers(&mut g), 2, "one or two");
    g.choose(Choice(0));
    assert_eq!(offered(&mut g, &all), all[..1]);
}

#[test]
fn a_number_of_targets_that_leaves_no_room_for_a_flagbearer_is_not_offered() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let all = [
        put(&mut g, them, &FLAG),
        put(&mut g, them, &LITTLE),
        put(&mut g, them, &TINY),
    ];
    begin(&mut g, me, &WITHIN);
    let d = g.current();
    if d.kind == DecisionKind::TargetCount {
        assert_eq!(
            d.candidates.option(Choice(0)),
            Some(Opt::Number(1)),
            "{d:?}"
        );
        assert_eq!(d.len(), 1, "two would leave the Flagbearer out: {d:?}");
        g.choose(Choice(0));
    }
    assert_eq!(offered(&mut g, &all), all[..1]);
}

#[test]
fn an_earlier_target_leaves_a_later_one_able_to_be_a_flagbearer() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let all = [put(&mut g, them, &FLAG), put(&mut g, them, &PLAIN)];
    put(&mut g, me, &OTHER);
    begin(&mut g, me, &THEIRS);
    // I control a creature too, but no Flagbearer, so I am no choice for the first target.
    assert_eq!(chosen(&g), [None, Some(all[0])]);
}

#[test]
fn a_mode_with_no_such_target_may_be_chosen() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    put(&mut g, them, &FLAG);
    let tapper = put(&mut g, them, &TAPPER);
    begin(&mut g, me, &MODAL);
    let d = g.current();
    assert_eq!(d.len(), 2, "both modes: {d:?}");
    g.choose(Choice(0));
    assert_eq!(offered(&mut g, &[tapper]), [tapper]);
}

#[test]
fn a_change_of_targets_need_not() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let flag = put(&mut g, them, &FLAG);
    let plain = put(&mut g, them, &PLAIN);
    begin(&mut g, me, &KILL);
    assert_eq!(chosen(&g), [Some(flag)]);
    begin(&mut g, me, &SWERVE);
    g.pass_both();
    let d = g.current();
    assert!(offers(&d, plain), "{d:?}");
}

#[test]
fn nothing_is_required_once_the_flagbearer_has_left() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    put(&mut g, them, &FLAG);
    let all = [put(&mut g, them, &PLAIN), put(&mut g, them, &OTHER)];
    begin(&mut g, me, &KILL);
    g.pass_both();
    begin(&mut g, me, &TWO);
    assert_eq!(offered(&mut g, &all), all);
}
