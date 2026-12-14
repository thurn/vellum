//! "You may choose not to untap this artifact during your untap step": the untap step's
//! question to the active player (see CR 502.3), shown with test artifacts that have Amber
//! Prison's abilities.

use vellum_card::effect::build::{sequence, target};
use vellum_card::phrases::MAY_STAY_TAPPED;
use vellum_card::{
    Ability, AbilityIx, CardDef, Cost, Duration, Effect, Face, Governed, ObjectAbility, Objects,
    Players, Purpose, RuleChange, SourceBound, SpecIx, TargetSpec, Types, When,
};

use super::LAND;
use super::cast::{Game, index_of};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{CardTable, Choice, Decision, DecisionKind, Opt, Profile};

/// A permanent card of the test pool: a 1/1 creature, or an artifact with no power.
macro_rules! permanent {
    ($name:expr, $types:expr, $abilities:expr $(,)?) => {
        CardDef {
            name: $name,
            shape: vellum_card::definition::Shape::Single,
            faces: &[Face {
                types: $types,
                power: match $types {
                    Types::ARTIFACT => None,
                    _ => Some(1),
                },
                toughness: match $types {
                    Types::ARTIFACT => None,
                    _ => Some(1),
                },
                abilities: $abilities,
                has_mana_cost: true,
                ..Face::EMPTY
            }],
            tokens: &[],
        }
    };
}

/// "You may choose not to untap this artifact during your untap step."
static KEEPER: CardDef = permanent!(
    "Test Keeper",
    Types::ARTIFACT,
    &[Ability::rule_change(&MAY_STAY_TAPPED)],
);

/// "This artifact doesn't untap during your untap step."
static NEVER_UNTAPS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::UntapInUntapStep(Objects::This),
    when: When::Never,
};

/// Both: it stays tapped whatever its controller chooses.
static FROZEN: CardDef = permanent!(
    "Test Frozen",
    Types::ARTIFACT,
    &[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::rule_change(&NEVER_UNTAPS),
    ],
);

const CREATURE: &[TargetSpec] = &[TargetSpec::creature()];

/// Amber Prison's lock: "That permanent doesn't untap during its controller's untap step".
static LOCK_TARGET: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::UntapInUntapStep(Objects::Target(SpecIx::new(0))),
    when: When::Never,
};

static LOCKS_TARGET: [Effect; 2] = [
    Effect::Tap(target()),
    Effect::ChangeRule {
        rule: &LOCK_TARGET,
        duration: Duration::WhileSource(SourceBound::TAPPED),
    },
];

/// Amber Prison without its {4}: "You may choose not to untap this artifact during your untap
/// step." and "{T}: Tap target creature. That creature doesn't untap during its controller's
/// untap step for as long as this artifact remains tapped."
static PRISON: CardDef = permanent!(
    "Test Prison",
    Types::ARTIFACT,
    &[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::TAP)
            .targeting(CREATURE)
            .effect(&const { sequence(&LOCKS_TARGET) }),
    ],
);

static PLAIN: CardDef = permanent!("Test Plain", Types::CREATURE, &[]);

static CARDS: CardTable = CardTable::new(&[&LAND, &KEEPER, &FROZEN, &PRISON, &PLAIN]);

fn game() -> Game {
    Game::with(
        &CARDS,
        &[
            (20, LAND.name),
            (3, KEEPER.name),
            (1, FROZEN.name),
            (1, PRISON.name),
            (2, PLAIN.name),
        ],
        Profile::EXACT,
    )
}

/// Gives `player` a tapped permanent of `name`.
fn tapped_on_battlefield(g: &mut Game, player: Seat, name: &str) -> Slot {
    let slot = g.give(player, name, Zone::Battlefield);
    g.s.board().set_tapped(slot, true);
    slot
}

/// Plays on from `g`'s turn, passing priority and declaring no attackers, until the untap
/// step asks which permanents stay tapped, or `player`'s next turn has passed its untap step
/// without asking.
fn next_question(g: &mut Game, player: Seat) -> Option<Decision> {
    let start = g.s.turn().number();
    loop {
        let d = g.decide();
        if d.prompt.purpose == Purpose::KeepTapped {
            return Some(d);
        }
        let turn = g.s.turn();
        if turn.number() > start && turn.active() == player && d.kind == DecisionKind::Priority {
            return None;
        }
        match d.kind {
            DecisionKind::Priority => g.pick(Opt::Pass),
            DecisionKind::Attacker => g.pick(Opt::Done),
            _ => g.choose(Choice(0)),
        }
    }
}

/// Whether `d` offers the permanent in `slot`.
fn offers(d: &Decision, slot: Slot) -> bool {
    index_of(d, Opt::Object(slot)).is_some()
}

fn tapped(g: &Game, slot: Slot) -> bool {
    g.s.object(slot).is_tapped()
}

#[test]
fn the_active_player_is_asked_about_a_tapped_permanent_with_the_rule() {
    let mut g = game();
    let me = g.me;
    let keeper = tapped_on_battlefield(&mut g, me, KEEPER.name);
    let d = next_question(&mut g, me).expect("the untap step asks");
    assert_eq!((g.s.turn().active(), d.player), (me, me));
    assert_eq!(g.s.turn().step(), TurnStep::Untap);
    assert_eq!(d.kind, DecisionKind::ChooseUpTo);
    assert_eq!(d.candidates.option(Choice(0)), Some(Opt::Done));
    assert!(offers(&d, keeper));
    g.pick(Opt::Done);
    assert!(!tapped(&g, keeper), "the end untaps it");
}

#[test]
fn no_question_while_the_permanent_is_untapped() {
    let mut g = game();
    let me = g.me;
    g.give(me, KEEPER.name, Zone::Battlefield);
    assert!(next_question(&mut g, me).is_none());
}

#[test]
fn the_player_who_is_not_active_is_not_asked() {
    // The opponent's untap step comes first: their own untapped permanents are not asked
    // about, and nothing of the other player's is.
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let keeper = tapped_on_battlefield(&mut g, me, KEEPER.name);
    let d = next_question(&mut g, me).expect("the untap step asks");
    assert_eq!(g.s.turn().active(), me, "not in the opponent's untap step");
    assert_ne!(d.player, them);
    g.pick(Opt::Object(keeper));
    assert!(tapped(&g, keeper));
}

#[test]
fn of_two_permanents_one_is_kept_tapped() {
    // The two are alike, so the first question offers one of them for both (architecture
    // §7.2), and the next offers the other.
    let mut g = game();
    let me = g.me;
    let a = tapped_on_battlefield(&mut g, me, KEEPER.name);
    let b = tapped_on_battlefield(&mut g, me, KEEPER.name);
    let d = next_question(&mut g, me).expect("the untap step asks");
    let first = if offers(&d, a) { a } else { b };
    let second = if first == a { b } else { a };
    g.pick(Opt::Object(first));
    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::KeepTapped, "asked again");
    assert!(!offers(&d, first), "the kept one is not offered again");
    assert!(offers(&d, second));
    g.pick(Opt::Done);
    assert!(tapped(&g, first));
    assert!(!tapped(&g, second));
}

#[test]
fn the_answer_is_given_no_priority_in_the_untap_step() {
    // CR 502.4: "No player receives priority during the untap step".
    let mut g = game();
    let me = g.me;
    let keeper = tapped_on_battlefield(&mut g, me, KEEPER.name);
    next_question(&mut g, me).expect("the untap step asks");
    g.pick(Opt::Object(keeper));
    let d = g.decide();
    assert_ne!(g.s.turn().step(), TurnStep::Untap);
    assert_eq!(d.kind, DecisionKind::Priority);
}

#[test]
fn a_permanent_that_does_not_untap_anyway_is_not_offered() {
    let mut g = game();
    let me = g.me;
    let frozen = tapped_on_battlefield(&mut g, me, FROZEN.name);
    assert!(next_question(&mut g, me).is_none(), "nothing to choose");
    assert!(tapped(&g, frozen));
    // With another permanent to ask about, it is still left out.
    let keeper = tapped_on_battlefield(&mut g, me, KEEPER.name);
    let d = next_question(&mut g, me).expect("the untap step asks");
    assert!(!offers(&d, frozen));
    assert!(offers(&d, keeper));
}

#[test]
fn a_source_kept_tapped_keeps_its_lock() {
    // The lock is read as the permanents untap, after the answer: a source kept tapped still
    // holds the creature it locks, and untapped, it lets go of it at the next check.
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let prison = g.give(me, PRISON.name, Zone::Battlefield);
    let creature = g.give(them, PLAIN.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: prison,
        ability: ObjectAbility::Own(AbilityIx::new(1)),
    });
    let d = g.current();
    if d.kind != DecisionKind::Priority {
        let c = super::cast::object_index(&d, creature)
            .or_else(|| index_of(&d, Opt::Object(creature)))
            .expect("the creature is a target");
        g.choose(c);
    }
    g.pass_both();
    assert!(tapped(&g, prison) && tapped(&g, creature));
    next_question(&mut g, me).expect("the untap step asks");
    assert_eq!(g.s.turn().active(), me);
    assert!(
        tapped(&g, creature),
        "it stayed tapped in its controller's untap step"
    );
    g.pick(Opt::Object(prison));
    assert!(tapped(&g, prison));
    assert!(
        next_question(&mut g, me).is_some(),
        "asked again a turn later"
    );
    assert!(
        tapped(&g, creature),
        "still locked through its controller's untap step"
    );
    g.pick(Opt::Done);
    assert!(!tapped(&g, prison));
    g.decide();
    assert!(
        g.s.effects().is_empty(),
        "untapping the source ends the lock"
    );
}
