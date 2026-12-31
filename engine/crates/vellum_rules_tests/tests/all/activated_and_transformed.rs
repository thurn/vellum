//! Whether a permanent was activated this turn ([`Filter::ActivatedThisTurn`]), which objects are
//! double-faced ([`Filter::DoubleFaced`]) and which permanents are transformed
//! ([`Filter::Transformed`]).

use vellum_card::definition::{Shape, card, card_with_shape};
use vellum_card::effect::build::{
    create_copy, create_copy_except, destroy, gain_life, target, transform, you,
};
use vellum_card::prelude::mana;
use vellum_card::{CopyChange, CopyException, ExceptIx, ObjectAbility, Words};

use super::LAND;
use super::cast::{Game, cast, object_index};
use crate::facade::card::{
    Ability, AbilityIx, CardDef, Cost, Face, FaceIx, ManaColor, ManaSet, TargetSpec, Types,
};
use crate::facade::filter::{Evaluate, Filter};
use crate::facade::ids::Slot;
use crate::facade::state::{Duration, Zone};
use crate::facade::{CardTable, Decklist, Opt, Profile};

const fn bear(name: &'static str) -> Face {
    Face::EMPTY
        .named(name)
        .cost(mana("{0}"))
        .types(Types::CREATURE)
        .power_toughness(2, 2)
}

static WEREWOLF: CardDef = card_with_shape(
    "Test Werewolf",
    Shape::Transforming,
    &[
        bear("Test Werewolf").for_shape(Shape::Transforming, FaceIx::FRONT),
        bear("Test Howler").for_shape(Shape::Transforming, FaceIx::BACK),
    ],
);

static MODAL: CardDef = card_with_shape(
    "Test Modal",
    Shape::Modal,
    &[
        bear("Test Modal").for_shape(Shape::Modal, FaceIx::FRONT),
        bear("Test Modal Back").for_shape(Shape::Modal, FaceIx::BACK),
    ],
);

/// A planeswalker with "0: You gain 1 life." and "{T}: Add {G}."
static WALKER: CardDef = card(
    "Test Walker",
    &[Face::EMPTY
        .types(Types::PLANESWALKER)
        .loyalty(3)
        .abilities(&[
            Ability::loyalty(0).effect(&gain_life(you(), 1)),
            Ability::mana(Cost::TAP, ManaSet::one(ManaColor::Green)),
        ])],
);

/// {0}: "Destroy target permanent that was activated this turn."
static SHORT: CardDef = card(
    "Test Short",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::permanent(Filter::ActivatedThisTurn)])
            .effect(&destroy(target()))])],
);

/// {G}: "You gain 1 life."
static BLOOM: CardDef = card(
    "Test Bloom",
    &[Face::EMPTY
        .cost(mana("{G}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);

/// {0}: "Create a token that's a copy of target creature."
static COPIER: CardDef = card(
    "Test Copier",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::creature()])
            .effect(&create_copy(you(), target()))])],
);

/// {0}: "Create a token that's a copy of target creature, except it's 4/4."
static RESIZER: CardDef = card(
    "Test Resizer",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::SORCERY)
        .excepts(&[CopyException(&[CopyChange::PowerToughness(4, 4)])])
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::creature()])
            .effect(&create_copy_except(you(), target(), ExceptIx::new(0)))])],
);

/// {0}: "Transform target creature."
static TURNER: CardDef = card(
    "Test Turner",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::creature()])
            .effect(&transform(target()))])],
);

static BEAR: CardDef = card("Test Bear", &[bear("Test Bear")]);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &WEREWOLF, &MODAL, &WALKER, &SHORT, &BLOOM, &COPIER, &RESIZER, &TURNER, &BEAR,
]);
const DECK: &Decklist = &[
    (20, "Test Land"),
    (3, "Test Werewolf"),
    (3, "Test Modal"),
    (2, "Test Walker"),
    (2, "Test Short"),
    (2, "Test Bloom"),
    (2, "Test Copier"),
    (2, "Test Resizer"),
    (2, "Test Turner"),
    (2, "Test Bear"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn is(g: &Game, filter: Filter, slot: Slot) -> bool {
    filter.matches(&g.s, &g.t, slot, g.me, &Words::NONE)
}

fn turn_over(g: &mut Game, slot: Slot) {
    let permanent = g.s.permanent_at(slot).expect("a permanent");
    g.s.transform_permanent(&g.t, permanent, FaceIx::BACK);
    g.current();
}

#[test]
fn both_kinds_of_double_faced_card_are_double_faced_in_every_zone() {
    let mut g = game();
    for zone in [Zone::Hand, Zone::Graveyard, Zone::Battlefield] {
        for name in [WEREWOLF.name, MODAL.name] {
            let slot = g.give(g.me, name, zone);
            assert!(is(&g, Filter::DoubleFaced, slot), "{name} {zone:?}");
            assert!(!is(&g, Filter::Transformed, slot), "{name} {zone:?}");
        }
    }
    let land = g.give(g.me, LAND.name, Zone::Battlefield);
    assert!(!is(&g, Filter::DoubleFaced, land));
}

/// See CR 701.27h, and the rulings of the cards that ask: a modal double-faced permanent is never
/// transformed.
#[test]
fn only_a_nonmodal_permanent_with_its_back_face_up_is_transformed() {
    let mut g = game();
    let wolf = g.give(g.me, WEREWOLF.name, Zone::Battlefield);
    let modal = g.give(g.me, MODAL.name, Zone::Battlefield);
    turn_over(&mut g, wolf);
    turn_over(&mut g, modal);
    assert!(is(&g, Filter::Transformed, wolf));
    assert!(!is(&g, Filter::Transformed, modal));
}

/// See CR 707.8a: a token copy of a double-faced permanent is double-faced and has the same face up.
#[test]
fn a_token_copy_of_a_transformed_permanent_is_transformed() {
    let mut g = game();
    let wolf = g.give(g.me, WEREWOLF.name, Zone::Battlefield);
    turn_over(&mut g, wolf);
    let token = token_copy(&mut g, COPIER.name);
    assert!(is(&g, Filter::DoubleFaced, token));
    assert!(is(&g, Filter::Transformed, token));
}

/// The token that the sorcery `spell` creates, a copy of the only creature on the battlefield.
fn token_copy(g: &mut Game, spell: &str) -> Slot {
    resolve(g, spell);
    (g.s.battlefield().iter().copied())
        .find(|&slot| g.s.object(slot).is_token())
        .expect("a token")
}

/// Casts and resolves the sorcery `spell`, which has one legal target.
fn resolve(g: &mut Game, spell: &str) {
    let card = g.give(g.me, spell, Zone::Hand);
    g.pick(cast(card));
    g.pass_both();
}

fn becomes_copy(g: &mut Game, slot: Slot, of: Slot, duration: Duration) {
    let permanent = g.s.permanent_at(slot).expect("a permanent");
    let (source, values) = (g.s.card_really_is(slot), g.s.copiable(of));
    (g.s.become_copy(&g.t, source, permanent, values, duration)).expect("room for the copy");
    g.current();
    g.s.check_invariants(&g.t).expect("the invariants hold");
}

fn end_turn_effects(g: &mut Game) {
    g.s.expire(Duration::EndOfTurn);
    g.current();
    g.s.check_invariants(&g.t).expect("the invariants hold");
}

/// The name of the face that the permanent in `slot` shows, and whether it is a transformed permanent.
fn shows(g: &Game, slot: Slot) -> (&'static str, bool) {
    let (card, face) = g.s.definition(slot).record(&g.t);
    let name = g.t.def(card).face_name(face);
    (name, is(g, Filter::Transformed, slot))
}

/// See CR 707.2, and see CR 701.27h: which face is up is no characteristic, so a copy effect leaves
/// it alone.
#[test]
fn a_transformed_permanent_that_becomes_a_copy_keeps_its_back_face_up() {
    let mut g = game();
    let wolf = g.give(g.me, WEREWOLF.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    turn_over(&mut g, wolf);
    becomes_copy(&mut g, wolf, bear, Duration::EndOfTurn);
    assert_eq!(shows(&g, wolf), ("Test Bear", true));
    end_turn_effects(&mut g);
    assert_eq!(shows(&g, wolf), ("Test Howler", true));
    assert_eq!(g.s.object(wolf).face(), FaceIx::BACK);
}

#[test]
fn a_permanent_that_becomes_a_copy_of_a_transformed_one_is_not_transformed() {
    let mut g = game();
    let howler = g.give(g.me, WEREWOLF.name, Zone::Battlefield);
    let wolf = g.give(g.me, WEREWOLF.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    turn_over(&mut g, howler);
    for (slot, own) in [(wolf, WEREWOLF.name), (bear, BEAR.name)] {
        becomes_copy(&mut g, slot, howler, Duration::EndOfTurn);
        assert_eq!(shows(&g, slot), ("Test Howler", false));
        end_turn_effects(&mut g);
        assert_eq!(shows(&g, slot), (own, false));
    }
}

/// The example of CR 701.27d: a double-faced card that is a copy of a single-faced one transforms,
/// and is still the copy until the effect ends.
#[test]
fn a_double_faced_permanent_turns_over_under_a_single_faced_copy() {
    let mut g = game();
    let wolf = g.give(g.me, WEREWOLF.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Hand);
    becomes_copy(&mut g, wolf, bear, Duration::EndOfTurn);
    assert_eq!(shows(&g, wolf), ("Test Bear", false));
    resolve(&mut g, TURNER.name);
    assert_eq!(shows(&g, wolf), ("Test Bear", true));
    end_turn_effects(&mut g);
    assert_eq!(shows(&g, wolf), ("Test Howler", true));
}

/// Both a plain token copy and one with an exception, which is a copy effect of its own, are
/// double-faced tokens (see CR 707.8a), whatever they become a copy of later.
#[test]
fn a_double_faced_token_that_becomes_a_copy_remembers_its_own_faces() {
    for spell in [COPIER.name, RESIZER.name] {
        for duration in [Duration::EndOfTurn, Duration::Indefinite] {
            let mut g = game();
            g.give(g.me, WEREWOLF.name, Zone::Battlefield);
            let token = token_copy(&mut g, spell);
            let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
            turn_over(&mut g, token);
            assert_eq!(shows(&g, token), ("Test Howler", true), "{spell}");
            becomes_copy(&mut g, token, bear, duration);
            assert_eq!(
                shows(&g, token),
                ("Test Bear", true),
                "{spell} {duration:?}"
            );
            assert!(is(&g, Filter::DoubleFaced, token), "{spell} {duration:?}");
            end_turn_effects(&mut g);
            let name = if duration == Duration::EndOfTurn {
                "Test Howler"
            } else {
                "Test Bear"
            };
            assert_eq!(shows(&g, token), (name, true), "{spell} {duration:?}");
        }
    }
}

/// A token made as a copy with an exception turns over under a later copy effect too.
#[test]
fn a_token_with_an_exception_turns_over_under_a_copy() {
    let mut g = game();
    let wolf = g.give(g.me, WEREWOLF.name, Zone::Battlefield);
    let token = token_copy(&mut g, RESIZER.name);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    becomes_copy(&mut g, token, bear, Duration::EndOfTurn);
    turn_over(&mut g, token);
    assert_eq!(shows(&g, token), ("Test Bear", true));
    end_turn_effects(&mut g);
    assert_eq!(shows(&g, token), ("Test Howler", true));
    assert_eq!(g.s.power(&g.t, token), 4);
    assert_eq!(shows(&g, wolf), (WEREWOLF.name, false));
}

/// See CR 701.27d: a single-faced token that is a copy of a double-faced permanent can't transform.
#[test]
fn a_single_faced_token_that_becomes_a_double_faced_copy_does_not_turn_over() {
    let mut g = game();
    g.give(g.me, BEAR.name, Zone::Battlefield);
    let token = token_copy(&mut g, COPIER.name);
    let wolf = g.give(g.me, WEREWOLF.name, Zone::Hand);
    becomes_copy(&mut g, token, wolf, Duration::Indefinite);
    assert!(!is(&g, Filter::DoubleFaced, token));
    let card = g.give(g.me, TURNER.name, Zone::Hand);
    g.pick(cast(card));
    let d = g.current();
    g.choose(object_index(&d, token).expect("the token is a legal target"));
    g.pass_both();
    assert_eq!(shows(&g, token), (WEREWOLF.name, false));
}

/// The loyalty ability of a Test Walker.
fn activate(slot: Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    }
}

/// The ruling: "A planeswalker was 'activated' during a turn if one of its abilities was activated
/// that turn. This includes its loyalty abilities and any other activated abilities it may have."
#[test]
fn a_planeswalker_is_activated_by_any_ability_until_the_turn_ends() {
    for for_mana in [false, true] {
        let mut g = game();
        let walker = g.give(g.me, WALKER.name, Zone::Battlefield);
        let other = g.give(g.me, WALKER.name, Zone::Battlefield);
        let short = g.give(g.me, SHORT.name, Zone::Hand);
        g.main(g.me);
        assert!(!g.offers_cast(short), "nothing was activated yet");
        // With no land on the battlefield, the untapped Walker pays for the spell.
        if for_mana {
            let bloom = g.give(g.me, BLOOM.name, Zone::Hand);
            g.s.board().set_tapped(other, true);
            g.pick(cast(bloom));
        } else {
            g.pick(activate(walker));
        }
        assert!(is(&g, Filter::ActivatedThisTurn, walker), "{for_mana}");
        assert!(!is(&g, Filter::ActivatedThisTurn, other));
        assert!(g.offers_cast(short));
        g.s.begin_turn(&g.t).unwrap();
        assert!(!is(&g, Filter::ActivatedThisTurn, walker), "a turn later");
    }
}

/// A double-faced source whose front replaces lethal life loss. The other player
/// controls the original, so only the copy can save its controller.
fn copy_replacement(double_faced: bool) -> (Game, Slot) {
    use vellum_card::{Replaced, Replacement, Rewrite};
    static SAVER: CardDef = card_with_shape(
        "Test Saver",
        Shape::Transforming,
        &[
            bear("Test Saver")
                .for_shape(Shape::Transforming, FaceIx::FRONT)
                .abilities(&[Ability::replacing(&Replacement {
                    replaces: Replaced::LifeReducedToZeroOrLess,
                    rewrite: Rewrite::TransformAndSetLifeOrLose(3),
                })]),
            bear("Test Saved").for_shape(Shape::Transforming, FaceIx::BACK),
        ],
    );
    static TABLE: CardTable = CardTable::new(&[&LAND, &WEREWOLF, &SAVER]);
    let deck: &Decklist = &[(34, "Test Land"), (3, "Test Werewolf"), (3, "Test Saver")];
    let mut g = Game::with(&TABLE, deck, Profile::EXACT);
    let source = g.give(g.them, SAVER.name, Zone::Battlefield);
    let name = if double_faced {
        WEREWOLF.name
    } else {
        LAND.name
    };
    let copy = g.give(g.me, name, Zone::Battlefield);
    let values = g.s.copiable(source);
    let permanent = g.s.permanent_at(copy).unwrap();
    let card = g.s.card_really_is(copy);
    g.s.become_copy(&g.t, card, permanent, values, Duration::EndOfTurn)
        .unwrap();
    g.current();
    (g, copy)
}

fn lethal_loss(g: &mut Game) {
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::game::life::lose(&mut game, g.me, 20).unwrap();
    assert_eq!(g.s.player(g.me).life(), 3);
}

#[test]
fn a_double_faced_copy_turns_over_but_keeps_the_replacement() {
    let (mut g, copy) = copy_replacement(true);
    for _ in 0..2 {
        lethal_loss(&mut g);
        assert_eq!(g.s.object(copy).face(), FaceIx::FRONT);
        assert!(g.s.outcome().is_none());
    }
}

#[test]
fn a_single_faced_copy_fails_to_transform_and_loses_after_setting_life() {
    let (mut g, _) = copy_replacement(false);
    lethal_loss(&mut g);
    assert!(g.s.outcome().is_some());
}

/// CR 701.27g: if a permanent has two transform triggers waiting on the stack, resolving the
/// second ignores the transform because the permanent has already transformed since the second
/// ability was put on the stack.
#[test]
fn a_pair_of_transform_triggers_only_transforms_once() {
    use vellum_card::effect::build::{if_then, if_you_do, may_pay, sequence, this, transform};
    use vellum_card::{Players, Trigger, TurnStep};

    static PAIR_EFFECT: vellum_card::Effect = sequence(&[
        may_pay(you(), mana("{0}")),
        if_then(if_you_do(), &transform(this())),
    ]);
    static TWICE: CardDef = card_with_shape(
        "Test Twice",
        Shape::Transforming,
        &[
            bear("Test Twice")
                .for_shape(Shape::Transforming, FaceIx::FRONT)
                .abilities(&[
                    Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
                        .effect(&PAIR_EFFECT),
                    Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
                        .effect(&PAIR_EFFECT),
                ]),
            bear("Test Twice Back").for_shape(Shape::Transforming, FaceIx::BACK),
        ],
    );
    static TABLE: CardTable = CardTable::new(&[&LAND, &TWICE]);
    let deck: &Decklist = &[(36, "Test Land"), (4, "Test Twice")];
    let mut g = Game::with(&TABLE, deck, Profile::EXACT);
    let perm = g.give(g.me, TWICE.name, Zone::Battlefield);
    g.at(g.me, TurnStep::Draw);
    // Pass out of Draw into PrecombatMain so both PrecombatMain triggers fire at once.
    while g.s.turn().step() == TurnStep::Draw {
        let d = g.decide();
        match d.kind {
            crate::facade::decision::DecisionKind::Priority => g.pick(Opt::Pass),
            _ => g.choose(crate::facade::decision::Choice::at(0)),
        }
    }
    assert_eq!(g.s.turn().step(), TurnStep::PrecombatMain);
    assert_eq!(g.s.stack().len(), 2);
    // Drive both triggers, answering yes to pay {0} whenever asked.
    for _ in 0..16 {
        let d = g.decide();
        match d.kind {
            crate::facade::decision::DecisionKind::YesNo => g.pick(Opt::Yes),
            crate::facade::decision::DecisionKind::Priority if !g.s.stack().is_empty() => {
                g.pick(Opt::Pass);
            }
            crate::facade::decision::DecisionKind::Priority => break,
            _ => g.choose(crate::facade::decision::Choice::at(0)),
        }
    }
    assert_eq!(g.s.object(perm).face(), FaceIx::BACK);
}

/// `ChoiceEffect::PutTappedFromEither`: when a matching land is in both hand and graveyard, the
/// yes/no question exposes only the graveyard land in `about` (hiding the hand land), and
/// choosing the graveyard land puts it onto the battlefield tapped while leaving the hand land.
#[test]
fn put_tapped_from_either_picks_graveyard_land_without_leaking_hand() {
    use crate::facade::decision::{Candidates, DecisionKind};
    use vellum_card::{ChoiceEffect, Effect, Players, ZoneSet};

    static PUT_LAND: Effect = Effect::Choice(ChoiceEffect::PutTappedFromEither {
        player: Players::You,
        filter: Filter::Types(Types::LAND),
        zones: ZoneSet::HAND.union(ZoneSet::GRAVEYARD),
    });
    static SEEKER: CardDef = card(
        "Test Land Seeker",
        &[Face::EMPTY
            .cost(mana("{0}"))
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().effect(&PUT_LAND)])],
    );
    static TABLE: CardTable = CardTable::new(&[&LAND, &SEEKER]);
    let deck: &Decklist = &[(36, "Test Land"), (4, "Test Land Seeker")];
    let mut g = Game::with(&TABLE, deck, Profile::EXACT);
    let in_hand = g.give(g.me, LAND.name, Zone::Hand);
    let in_gy = g.give(g.me, LAND.name, Zone::Graveyard);
    let seeker = g.give(g.me, SEEKER.name, Zone::Hand);
    g.pick(cast(seeker));
    let mut saw_yes_no = false;
    let mut saw_pick = false;
    for _ in 0..16 {
        let d = g.decide();
        match d.kind {
            DecisionKind::Priority if !g.s.stack().is_empty() => g.pick(Opt::Pass),
            DecisionKind::Priority => break,
            DecisionKind::YesNo => {
                saw_yes_no = true;
                assert!(d.about.contains(in_gy));
                assert!(
                    !d.about.contains(in_hand),
                    "hand land must not be leaked in yes/no about set"
                );
                g.pick(Opt::Yes);
            }
            DecisionKind::ChooseObject => {
                saw_pick = true;
                let Candidates::Objects(objs) = d.candidates else {
                    panic!("expected object candidates");
                };
                assert!(crate::fixture_slots(objs).any(|s| s == in_gy));
                g.pick_object(in_gy);
            }
            other => panic!("unexpected {other:?}"),
        }
    }
    assert!(saw_yes_no && saw_pick);
    assert_eq!(g.s.object(in_gy).zone(), Zone::Battlefield);
    assert!(g.s.object(in_gy).is_tapped());
    assert_eq!(g.s.object(in_hand).zone(), Zone::Hand);
}

/// CR 701.68c, 707.2: blighting a stolen creature (owned by the opponent, controlled by `me`)
/// preserves it in the acted-on set so a tapped and attacking token copy is created under `me`'s
/// control with the end-step sacrifice trigger as a copiable exception.
#[test]
fn blight_and_copy_a_stolen_attacker() {
    use crate::facade::decision::{Choice, DecisionKind};
    use vellum_card::effect::build::{
        create_copies_arriving, if_then, if_you_do, may, sacrifice, sequence, this,
    };
    use vellum_card::{
        Amount, Arrival, CopyChange, CopyException, Effect, ExceptIx, GrantIx, KeywordEffect,
        Objects, Players, Trigger, TurnStep,
    };

    const ARRIVAL: Arrival = Arrival::attacking(Players::EachOpponent);
    static BLIGHT_COPY: Effect = sequence(&[
        may(
            you(),
            &Effect::Keyword(&KeywordEffect::Blight {
                player: Players::You,
                count: Amount::Fixed(1),
            }),
        ),
        if_then(
            if_you_do(),
            &create_copies_arriving(
                you(),
                Objects::Those,
                Amount::Fixed(1),
                Some(ExceptIx::new(0)),
                &ARRIVAL,
            ),
        ),
    ]);
    static COPIER_BLIGHT: CardDef = card(
        "Test Blight Copy",
        &[Face::EMPTY
            .cost(mana("{0}"))
            .types(Types::INSTANT)
            .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
            .grants(&[
                Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
                    .effect(&sacrifice(this())),
            ])
            .abilities(&[Ability::spell().effect(&BLIGHT_COPY)])],
    );
    static TABLE: CardTable = CardTable::new(&[&LAND, &WEREWOLF, &COPIER_BLIGHT]);
    let deck: &Decklist = &[
        (32, "Test Land"),
        (4, "Test Werewolf"),
        (4, "Test Blight Copy"),
    ];
    let mut g = Game::with(&TABLE, deck, Profile::EXACT);
    let stolen = g.give(g.them, WEREWOLF.name, Zone::Battlefield);
    g.s.board().set_controller(stolen, g.me);
    let spell = g.give(g.me, COPIER_BLIGHT.name, Zone::Hand);
    g.at(g.me, TurnStep::BeginningOfCombat);
    loop {
        let d = g.decide();
        match d.kind {
            DecisionKind::Priority if g.s.turn().step() == TurnStep::DeclareAttackers => break,
            DecisionKind::Priority => g.pick(Opt::Pass),
            DecisionKind::Attacker if g.s.object(stolen).is_attacking() => g.pick(Opt::Done),
            DecisionKind::Attacker => g.pick(Opt::attack(stolen)),
            DecisionKind::AttackTarget => g.pick(Opt::Defender(None)),
            other => panic!("unexpected {other:?}"),
        }
    }
    g.pick(cast(spell));
    let mut saw_yes_no = false;
    for _ in 0..16 {
        let d = g.decide();
        match d.kind {
            DecisionKind::YesNo => {
                saw_yes_no = true;
                g.pick(Opt::Yes);
            }
            DecisionKind::Priority if !g.s.stack().is_empty() => g.pick(Opt::Pass),
            DecisionKind::Priority if saw_yes_no => break,
            DecisionKind::Priority => g.pick(Opt::Pass),
            _ => g.choose(Choice::at(0)),
        }
        if saw_yes_no && g.s.stack().is_empty() {
            break;
        }
    }
    assert!(saw_yes_no, "should have asked whether to blight");
    assert_eq!(
        g.s.counters_of(stolen, crate::facade::state::CounterKind::MinusOne),
        1,
        "stolen attacker should have been blighted"
    );
    let token =
        g.s.battlefield()
            .iter()
            .copied()
            .find(|&slot| g.s.object(slot).is_token())
            .expect("token copy of stolen attacker");
    assert_eq!(g.s.controller(token), g.me);
    assert!(g.s.object(token).is_tapped());
    assert!(g.s.object(token).is_attacking());
}

/// CR 603.12: a reflexive trigger that returns a creature card from the graveyard chooses no
/// target until the optional tap happens; removing the graveyard card before that prevents it
/// from being targeted.
#[test]
fn reflexive_reanimation_defers_target_until_tap() {
    use crate::facade::card::{Subtypes, TargetKind};
    use crate::facade::decision::{Choice, DecisionKind};
    use crate::facade::state::TurnStep;
    use vellum_card::effect::build::{
        exile, may_choose, permanents, reflexive, return_to_battlefield, sequence, those, yours,
    };
    use vellum_card::{Effect, Objects, Prompt, Purpose, Subtype, Trigger};

    static OTHER_MERFOLK: Objects = Objects::Other(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Merfolk),
        yours(),
        Filter::Not(&Filter::Tapped),
    ])));
    static GUIDE_EFFECT: Effect = sequence(&[
        may_choose(you(), OTHER_MERFOLK, Prompt::new(Purpose::Choose).most(1)),
        Effect::Tap(those()),
        reflexive(vellum_card::Condition::Did, 1),
    ]);
    static GUIDE: CardDef = card(
        "Test Guide",
        &[Face::EMPTY
            .cost(mana("{0}"))
            .types(Types::CREATURE)
            .subtypes(Subtypes::of(&[Subtype::Merfolk]))
            .power_toughness(2, 2)
            .abilities(&[
                Ability::triggered(&Trigger::ATTACKS).effect(&GUIDE_EFFECT),
                Ability::triggered(&Trigger::REFLEXIVE)
                    .target(&TargetSpec::one(
                        TargetKind::GraveyardCard,
                        Filter::All(&[Filter::Types(Types::CREATURE), yours()]),
                    ))
                    .effect(&return_to_battlefield(target())),
            ])],
    );
    static EXILE_GY: CardDef = card(
        "Test Exile GY",
        &[Face::EMPTY
            .cost(mana("{0}"))
            .types(Types::INSTANT)
            .abilities(&[Ability::spell()
                .targeting(&[TargetSpec::one(TargetKind::GraveyardCard, Filter::Any)])
                .effect(&exile(target()))])],
    );
    static TABLE: CardTable = CardTable::new(&[&LAND, &WEREWOLF, &GUIDE, &EXILE_GY]);
    let deck: &Decklist = &[
        (28, "Test Land"),
        (4, "Test Werewolf"),
        (4, "Test Guide"),
        (4, "Test Exile GY"),
    ];
    let mut g = Game::with(&TABLE, deck, Profile::EXACT);
    let guide = g.give(g.me, GUIDE.name, Zone::Battlefield);
    let buddy = g.give(g.me, GUIDE.name, Zone::Battlefield);
    let gy_card = g.give(g.me, WEREWOLF.name, Zone::Graveyard);
    let hate = g.give(g.them, EXILE_GY.name, Zone::Hand);
    g.at(g.me, TurnStep::BeginningOfCombat);
    // Attack with `guide` alone; the attack trigger goes on the stack with no target chosen yet.
    loop {
        let d = g.decide();
        match d.kind {
            DecisionKind::Priority if g.s.turn().step() == TurnStep::DeclareAttackers => break,
            DecisionKind::Priority => g.pick(Opt::Pass),
            DecisionKind::Attacker if g.s.object(guide).is_attacking() => g.pick(Opt::Done),
            DecisionKind::Attacker => g.pick(Opt::attack(guide)),
            DecisionKind::AttackTarget => g.pick(Opt::Defender(None)),
            other => panic!("unexpected {other:?}"),
        }
    }
    assert_eq!(g.s.stack().len(), 1);
    // Opponent already has priority (me auto-passed); exile `gy_card` before the trigger resolves.
    assert_eq!(g.decide().player, g.them);
    g.pick(cast(hate));
    // `gy_card` is the only card in any graveyard, so it is auto-targeted if not offered.
    if g.decide().kind == DecisionKind::ChooseObject {
        g.pick_object(gy_card);
    }
    // Resolve both spells/triggers, choosing to tap `buddy` when asked.
    for _ in 0..16 {
        let d = g.decide();
        match d.kind {
            DecisionKind::YesNo => g.pick(Opt::Yes),
            DecisionKind::Priority if !g.s.stack().is_empty() => g.pick(Opt::Pass),
            DecisionKind::Priority => break,
            DecisionKind::ChooseObject => g.pick_object(buddy),
            _ => g.choose(Choice::at(0)),
        }
    }
    assert!(g.s.object(buddy).is_tapped());
    assert_eq!(g.s.object(gy_card).zone(), Zone::Exile);
}
