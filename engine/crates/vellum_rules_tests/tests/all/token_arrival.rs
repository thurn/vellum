//! How a created token arrives ([`vellum_card::Arrival`]): tapped, attacking, or with counters,
//! under the player who creates it.

use vellum_card::effect::build::{
    create_attacking_tokens, create_copies_arriving, create_tapped_tokens, create_tokens_arriving,
    each_opponent, permanents, target, you,
};
use vellum_card::{Amount, Arrival, CardDef, Effect, Face, LayerSpec, Modification, Types, card};

use crate::facade::card::{Ability, SpecIx, TargetKind, TargetSpec};
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Event;
use crate::facade::state::{AttackTarget, CounterKind, Target, TurnStep, Zone};
use crate::facade::{CardTable, GameTable, Profile, Scratch, State};
use vellum_kernel::format::Format;

use super::LAND;
use super::effects::resolve;
use super::events::{CARDS, DECK, INSECT, put};

/// An ability that does `effect`.
const fn does(effect: &'static Effect) -> Ability {
    Ability::activated(vellum_card::Cost::NONE).effect(effect)
}

static TAPPED_INSECT: Ability = does(&create_tapped_tokens(you(), &INSECT, 1));
static THEIR_TAPPED_INSECT: Ability = does(&create_tapped_tokens(each_opponent(), &INSECT, 1));
static ATTACKING_INSECT: Ability =
    does(&create_attacking_tokens(you(), &INSECT, 1, each_opponent()));
static THEIR_ATTACKING_INSECT: Ability = does(&create_attacking_tokens(
    each_opponent(),
    &INSECT,
    1,
    each_opponent(),
));
static COUNTED_INSECT: Ability = does(&create_tokens_arriving(
    you(),
    &INSECT,
    Amount::Fixed(1),
    Arrival {
        counters: &[(CounterKind::PlusOne, Amount::Fixed(2))],
        ..Arrival::NONE
    },
));
const ANY_PERMANENT: TargetSpec = TargetSpec::one(TargetKind::Permanent, Filter::Any);
static ATTACKING_COPY: Ability = does(&create_copies_arriving(
    you(),
    target(),
    Amount::Fixed(1),
    None,
    &Arrival::attacking(each_opponent()),
))
.targeting(&[ANY_PERMANENT]);

/// A game whose turn 1 is `active`'s, at `step`, with a land of `active`'s on the battlefield
/// to be the source of abilities.
fn game_at(step: TurnStep) -> (GameTable, State, Scratch, Seat, Slot) {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let mut s = State::new(&t, 1, Profile::EXACT).unwrap();
    let active = Seat::P0;
    s.board().begin_at(1, active, step);
    let mut x = Scratch::recording();
    let land = put(&t, &mut s, &mut x, active, "Test Land");
    x.events.drain();
    (t, s, x, active, land)
}

/// The one Insect token on the battlefield.
fn insect(s: &State, t: &GameTable) -> Slot {
    let mut insects = s
        .battlefield()
        .iter()
        .copied()
        .filter(|&slot| s.definition_name(t, slot) == "Test Insect");
    let insect = insects.next().expect("an Insect");
    assert!(insects.next().is_none(), "one Insect");
    insect
}

/// [CR 603.2e](https://yawgatog.com/resources/magic-rules/#R6032e): "An ability that triggers
/// when a permanent “becomes tapped” or “becomes untapped” doesn't trigger if the permanent
/// enters the battlefield in that state." A token created tapped is tapped, and nothing taps it.
#[test]
fn a_token_created_tapped_never_becomes_tapped() {
    let (t, mut s, mut x, _, land) = game_at(TurnStep::PrecombatMain);
    let source = s.object_ref(land);
    assert!(resolve(&t, &mut s, &mut x, source, &TAPPED_INSECT, &[], &[]).is_none());
    let token = insect(&s, &t);
    assert!(s.object(token).is_tapped());
    assert!(!x.events.drain().any(|e| matches!(e, Event::Tap { .. })));
}

/// [CR 111.2](https://yawgatog.com/resources/magic-rules/#R1112): "The player who creates a
/// token is its owner. The token enters the battlefield under that player's control." A tapped
/// token an opponent creates is theirs, and tapped.
#[test]
fn a_token_an_opponent_creates_is_theirs_and_arrives_tapped() {
    let (t, mut s, mut x, active, land) = game_at(TurnStep::PrecombatMain);
    let source = s.object_ref(land);
    assert!(resolve(&t, &mut s, &mut x, source, &THEIR_TAPPED_INSECT, &[], &[]).is_none());
    let token = insect(&s, &t);
    let opponent = Seat::P1;
    assert_ne!(active, opponent);
    assert_eq!(s.object(token).owner(), Some(opponent));
    assert_eq!(s.controller(token), opponent);
    assert!(s.object(token).is_tapped());
}

/// [CR 508.4](https://yawgatog.com/resources/magic-rules/#R5084): "If a creature is put onto
/// the battlefield attacking, its controller chooses which defending player ... it's attacking
/// as it enters the battlefield". Created in the declare attackers step, it is attacking.
#[test]
fn a_token_created_attacking_in_combat_is_attacking() {
    let (t, mut s, mut x, _, land) = game_at(TurnStep::DeclareAttackers);
    let source = s.object_ref(land);
    assert!(resolve(&t, &mut s, &mut x, source, &ATTACKING_INSECT, &[], &[]).is_none());
    let token = insect(&s, &t);
    assert!(s.object(token).is_tapped());
    assert!(s.object(token).is_attacking());
}

/// Outside combat there is no attacking player (see CR 506.2), so a token created "tapped and
/// attacking" in a main phase is only tapped.
#[test]
fn a_token_created_attacking_outside_combat_is_only_tapped() {
    let (t, mut s, mut x, _, land) = game_at(TurnStep::PrecombatMain);
    let source = s.object_ref(land);
    assert!(resolve(&t, &mut s, &mut x, source, &ATTACKING_INSECT, &[], &[]).is_none());
    let token = insect(&s, &t);
    assert!(s.object(token).is_tapped());
    assert!(!s.object(token).is_attacking());
}

/// [CR 506.3b](https://yawgatog.com/resources/magic-rules/#R5063b): "If an effect would put a
/// creature onto the battlefield attacking under the control of any player except an
/// attacking player, that creature does enter the battlefield, but it's never considered to
/// be an attacking creature."
#[test]
fn a_token_created_attacking_for_a_player_not_attacking_is_not_attacking() {
    let (t, mut s, mut x, _, land) = game_at(TurnStep::DeclareAttackers);
    let source = s.object_ref(land);
    assert!(
        resolve(
            &t,
            &mut s,
            &mut x,
            source,
            &THEIR_ATTACKING_INSECT,
            &[],
            &[]
        )
        .is_none()
    );
    let token = insect(&s, &t);
    assert_eq!(s.controller(token), Seat::P1);
    assert!(s.object(token).is_tapped());
    assert!(!s.object(token).is_attacking());
}

/// [CR 506.3a](https://yawgatog.com/resources/magic-rules/#R5063a): "If an effect would put a
/// noncreature permanent onto the battlefield attacking or blocking, the permanent does enter
/// the battlefield but it's never considered to be an attacking or blocking permanent." A copy
/// of a land created "tapped and attacking" is a tapped land out of combat.
#[test]
fn a_copy_of_a_noncreature_permanent_created_attacking_is_not_attacking() {
    let (t, mut s, mut x, active, land) = game_at(TurnStep::DeclareAttackers);
    let source = s.object_ref(land);
    // A creature would have to choose between the player and the planeswalker.
    put(&t, &mut s, &mut x, Seat::P1, "Test Walker");
    let targets = [Target::object(SpecIx::new(0), source)];
    assert!(resolve(&t, &mut s, &mut x, source, &ATTACKING_COPY, &targets, &[]).is_none());
    let copies: Vec<Slot> = s
        .battlefield()
        .iter()
        .copied()
        .filter(|&slot| slot != land && s.definition_name(&t, slot) == "Test Land")
        .collect();
    let [copy] = copies.as_slice() else {
        panic!("one copy, not {copies:?}");
    };
    assert_eq!(s.object(*copy).zone(), Zone::Battlefield);
    assert_eq!(s.controller(*copy), active);
    assert!(s.object(*copy).is_tapped());
    assert!(!s.object(*copy).is_attacking());
}

/// An enchantment that asks which creatures are attacking: "Attacking creatures have trample."
static BANNER: CardDef = card(
    "Test Banner",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Attacking),
            condition: None,
            modifications: &[Modification::AddKeywords(vellum_card::Keywords::TRAMPLE)],
        })])],
);
static WALKER: CardDef = card(
    "Test Bannered Walker",
    &[Face {
        types: Types::PLANESWALKER,
        loyalty: Some(3),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static INSECT_MAKER: CardDef = CardDef {
    tokens: &[&INSECT],
    ..card(
        "Test Insect Maker",
        &[Face::EMPTY.types(Types::ENCHANTMENT)],
    )
};
static BANNER_CARDS: CardTable = CardTable::new(&[&LAND, &BANNER, &WALKER, &INSECT_MAKER]);
static TWO_ATTACKING_INSECTS: Ability =
    does(&create_attacking_tokens(you(), &INSECT, 2, each_opponent()));

/// Each of two tokens created attacking may attack the planeswalker (see CR 508.4). A static
/// ability that asks which creatures are attacking is applied again after the first token's
/// choice, before the second token's is carried out.
#[test]
fn two_tokens_created_attacking_beside_a_static_ability_may_attack_one_planeswalker() {
    let mine = &[
        (1, "Test Banner"),
        (1, "Test Insect Maker"),
        (5, "Test Land"),
    ];
    let theirs = &[(1, "Test Bannered Walker"), (6, "Test Land")];
    let t = GameTable::new(Format::CONSTRUCTED, &BANNER_CARDS, [mine, theirs]).unwrap();
    let mut s = State::new(&t, 1, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::DeclareAttackers);
    let mut x = Scratch::new();
    let maker = put(&t, &mut s, &mut x, Seat::P0, "Test Insect Maker");
    put(&t, &mut s, &mut x, Seat::P0, "Test Banner");
    let walker = put(&t, &mut s, &mut x, Seat::P1, "Test Bannered Walker");
    let source = s.object_ref(maker);
    // Each token's answers are the player, then the planeswalker.
    let question = resolve(
        &t,
        &mut s,
        &mut x,
        source,
        &TWO_ATTACKING_INSECTS,
        &[],
        &[1, 1],
    );
    assert!(question.is_none());
    let insects: Vec<Slot> = (s.battlefield().iter().copied())
        .filter(|&slot| s.definition_name(&t, slot) == "Test Insect")
        .collect();
    assert_eq!(insects.len(), 2);
    for insect in insects {
        assert_eq!(
            s.object(insect).attack_target(),
            Some(AttackTarget::Planeswalker(walker))
        );
    }
}

/// [CR 122.6](https://yawgatog.com/resources/magic-rules/#R1226): an object "given counters as
/// it enters the battlefield" has them as it arrives.
#[test]
fn a_token_created_with_counters_has_them() {
    let (t, mut s, mut x, _, land) = game_at(TurnStep::PrecombatMain);
    let source = s.object_ref(land);
    assert!(resolve(&t, &mut s, &mut x, source, &COUNTED_INSECT, &[], &[]).is_none());
    let token = insect(&s, &t);
    assert_eq!(s.counters_of(token, CounterKind::PlusOne), 2);
    assert!(!s.object(token).is_tapped());
}

/// Which defender each token arriving attacking attacks is asked as it resolves (see
/// CR 508.4), so an ability that creates them says it may pause; tokens arriving only tapped
/// ask nothing.
#[test]
fn an_arrival_attacking_named_players_may_ask() {
    assert!(ATTACKING_INSECT.asks());
    assert!(ATTACKING_COPY.asks());
    assert!(!TAPPED_INSECT.asks());
}
