//! Effects that remove keyword abilities ([CR 613.1f]): "Layer 6: Ability-adding effects,
//! keyword counters, ability-removing effects, and effects that say an object can't have an
//! ability are applied." "Loses [keywords]" applies in timestamp order with the grants, so a
//! later grant gives a keyword back; "can't have or gain [keywords]" wins over every grant
//! ([CR 101.2]): "When a rule or effect allows or directs something to happen, and another
//! effect states that it can't happen, the 'can't' effect takes precedence." Losing hexproof
//! loses every "hexproof from" ([CR 702.11e]).
//!
//! A test-only ability stands in for Shadowspear's "Permanents your opponents control lose
//! hexproof and indestructible until end of turn", and a test-only creature for Archetype
//! of Courage.
//!
//! [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
//! [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
//! [CR 702.11e]: https://yawgatog.com/resources/magic-rules/#R70211e

use vellum_card::effect::build::{add_counters, destroy, modify, permanents, target};
use vellum_card::phrases::creature_you_control;
use vellum_card::{Colors, CounterKind, Keywords, Players, SpecIx, TargetSpec};

use crate::facade::card::{Ability, CardDef, Face, LayerSpec, Modification, Types};
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Sink;
use crate::facade::state::{Duration, Target, TurnStep, Zone};
use crate::facade::zone::Place;
use crate::facade::{CardTable, GameTable, Profile, Scratch, State, continuous::layers};
use vellum_kernel::format::Format;

use super::LAND;
use super::effects::resolve;
use super::events::find;

/// Shadowspear's activated ability: "Permanents your opponents control lose hexproof and
/// indestructible until end of turn."
static SPEAR: Ability = Ability::spell().effect(&modify(
    permanents(Filter::Whose(&Players::EachOpponent)),
    &[Modification::LoseKeywords(
        Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
    )],
    vellum_card::Duration::EndOfTurn,
));

/// "Destroy all creatures."
static WRATH: Ability =
    Ability::spell().effect(&destroy(permanents(Filter::Types(Types::CREATURE))));

static CREATURE: TargetSpec = TargetSpec::permanent(Filter::Types(Types::CREATURE));

/// "Target creature gains hexproof until end of turn."
static SHIELD: Ability = Ability::spell().target(&CREATURE).effect(&modify(
    target(),
    &[Modification::AddKeywords(Keywords::HEXPROOF)],
    vellum_card::Duration::EndOfTurn,
));

/// "Target creature gains first strike until end of turn."
static SWIFTNESS: Ability = Ability::spell().target(&CREATURE).effect(&modify(
    target(),
    &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
    vellum_card::Duration::EndOfTurn,
));

/// "All creatures get +1/+0 and gain first strike and flying until end of turn."
static RALLY: Ability = Ability::spell().effect(&modify(
    permanents(Filter::Types(Types::CREATURE)),
    &[
        Modification::ModifyPt(1, 0),
        Modification::AddKeywords(Keywords::FIRST_STRIKE.union(Keywords::FLYING)),
    ],
    vellum_card::Duration::EndOfTurn,
));

/// "Put a first strike counter on target creature."
static FIRST_STRIKE_COUNTER: Ability =
    Ability::spell()
        .target(&CREATURE)
        .effect(&add_counters(target(), CounterKind::FirstStrike, 1));

/// A sorcery that holds every test ability, so that the game knows each one's mechanics.
static SPELLS: CardDef = CardDef {
    name: "Test Spells",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::SORCERY,
        abilities: &[SPEAR, WRATH, SHIELD, SWIFTNESS, RALLY, FIRST_STRIKE_COUNTER],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A creature face with these types, power, toughness and keywords.
const fn creature(types: Types, power: i8, toughness: i8, keywords: Keywords) -> Face {
    Face {
        types,
        power: Some(power),
        toughness: Some(toughness),
        keywords,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

/// Darksteel Myr: a 0/1 indestructible artifact creature.
static MYR: CardDef = CardDef {
    name: "Test Myr",
    shape: vellum_card::definition::Shape::Single,
    faces: &[creature(
        Types::ARTIFACT.union(Types::CREATURE),
        0,
        1,
        Keywords::INDESTRUCTIBLE,
    )],
    tokens: &[],
};

/// A 2/2 with hexproof.
static WARDED: CardDef = CardDef {
    name: "Test Warded",
    shape: vellum_card::definition::Shape::Single,
    faces: &[creature(Types::CREATURE, 2, 2, Keywords::HEXPROOF)],
    tokens: &[],
};

/// A 2/2 with hexproof from blue and from monocolored.
static FROM_BLUE: CardDef = CardDef {
    name: "Test From Blue",
    shape: vellum_card::definition::Shape::Single,
    faces: &[creature(
        Types::CREATURE,
        2,
        2,
        Keywords::hexproof_from(Colors::BLUE).union(Keywords::HEXPROOF_FROM_MONOCOLORED),
    )],
    tokens: &[],
};

/// A 2/2 with first strike and flying.
static DUELIST: CardDef = CardDef {
    name: "Test Duelist",
    shape: vellum_card::definition::Shape::Single,
    faces: &[creature(
        Types::CREATURE,
        2,
        2,
        Keywords::FIRST_STRIKE.union(Keywords::FLYING),
    )],
    tokens: &[],
};

/// Archetype of Courage: "Creatures you control have first strike. Creatures your opponents
/// control lose first strike and can't have or gain first strike."
static ARCHETYPE: CardDef = CardDef {
    name: "Test Archetype",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT.union(Types::CREATURE),
        power: Some(2),
        toughness: Some(2),
        abilities: &[
            Ability::static_ability(&LayerSpec {
                affected: permanents(creature_you_control()),
                condition: None,
                modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            }),
            Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ])),
                condition: None,
                modifications: &[
                    Modification::LoseKeywords(Keywords::FIRST_STRIKE),
                    Modification::CantHaveKeywords(Keywords::FIRST_STRIKE),
                ],
            }),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[
    &LAND, &SPELLS, &MYR, &WARDED, &FROM_BLUE, &DUELIST, &ARCHETYPE,
]);

/// A game in the first player's main phase, each deck holding two of each card.
fn game() -> (GameTable, State) {
    let deck: &[(u8, &str)] = &[
        (2, "Test Spells"),
        (2, "Test Myr"),
        (2, "Test Warded"),
        (2, "Test From Blue"),
        (2, "Test Duelist"),
        (2, "Test Archetype"),
        (8, "Test Land"),
    ];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).unwrap();
    let mut s = State::new(&t, 3, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    (t, s)
}

fn refresh(t: &GameTable, s: &mut State) {
    layers::refresh(s, t, &mut Sink::off()).unwrap();
}

/// One of `player`'s cards called `name` enters the battlefield.
fn enters(t: &GameTable, s: &mut State, player: Seat, name: &str) -> Slot {
    let slot = find(s, t, player, name);
    s.board().place(slot, Zone::Battlefield).unwrap();
    refresh(t, s);
    slot
}

/// The first player's `ability` resolves, aimed at `at` if it targets.
fn resolves(t: &GameTable, s: &mut State, ability: &'static Ability, at: Option<Slot>) {
    let spells = s.object_ref(find(s, t, Seat::P0, "Test Spells"));
    let targets: Vec<Target> = at
        .map(|slot| Target::object(SpecIx::new(0), s.object_ref(slot)))
        .into_iter()
        .collect();
    let mut scratch = Scratch::recording();
    assert!(resolve(t, s, &mut scratch, spells, ability, &targets, &[]).is_none());
    refresh(t, s);
}

fn has(s: &State, slot: Slot, keywords: Keywords) -> bool {
    s.derived(slot).keywords.contains(keywords)
}

/// Runs the state-based actions once.
fn state_based_actions(t: &GameTable, s: &mut State) {
    crate::facade::sba::check(s, t, &mut Sink::off()).unwrap();
}

/// After Shadowspear's ability, a destroy-all effect destroys the opponent's Darksteel Myr,
/// which has lost indestructible, and not its controller's own.
#[test]
fn a_lost_indestructible_lets_destroy_all_destroy_it() {
    let (t, mut s) = game();
    let theirs = enters(&t, &mut s, Seat::P1, "Test Myr");
    let mine = enters(&t, &mut s, Seat::P0, "Test Myr");
    resolves(&t, &mut s, &SPEAR, None);
    assert!(!has(&s, theirs, Keywords::INDESTRUCTIBLE));
    assert!(has(&s, mine, Keywords::INDESTRUCTIBLE));
    resolves(&t, &mut s, &WRATH, None);
    assert_eq!(s.object(theirs).zone(), Zone::Graveyard);
    assert_eq!(s.object(mine).zone(), Zone::Battlefield);
}

/// The set the ability affects is fixed as it resolves (see [CR 611.2c]): "the set of objects
/// it affects is determined when that continuous effect begins. After that point, the set
/// won't change." A permanent that enters afterwards keeps hexproof.
///
/// [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
#[test]
fn a_permanent_that_enters_after_it_resolves_keeps_hexproof() {
    let (t, mut s) = game();
    let before = enters(&t, &mut s, Seat::P1, "Test Warded");
    resolves(&t, &mut s, &SPEAR, None);
    let after = enters(&t, &mut s, Seat::P1, "Test Warded");
    assert!(!has(&s, before, Keywords::HEXPROOF));
    assert!(has(&s, after, Keywords::HEXPROOF));
}

/// Hexproof granted by an effect with a later timestamp applies after the loss (see
/// [CR 613.7]): "An effect with an earlier timestamp is applied before an effect with a later
/// timestamp."
///
/// [CR 613.7]: https://yawgatog.com/resources/magic-rules/#R6137
#[test]
fn hexproof_granted_after_the_loss_is_kept() {
    let (t, mut s) = game();
    let warded = enters(&t, &mut s, Seat::P1, "Test Warded");
    resolves(&t, &mut s, &SPEAR, None);
    assert!(!has(&s, warded, Keywords::HEXPROOF));
    resolves(&t, &mut s, &SHIELD, Some(warded));
    assert!(has(&s, warded, Keywords::HEXPROOF));
}

/// Losing hexproof loses "hexproof from blue" and "hexproof from monocolored" too (see [CR 702.11e]): "Any effect that causes
/// an object to lose hexproof will cause an object to lose all 'hexproof from [quality]'
/// abilities."
///
/// [CR 702.11e]: https://yawgatog.com/resources/magic-rules/#R70211e
#[test]
fn losing_hexproof_loses_hexproof_from_a_quality() {
    let (t, mut s) = game();
    let from_blue = enters(&t, &mut s, Seat::P1, "Test From Blue");
    assert_eq!(
        s.derived(from_blue).keywords.hexproof_colors(),
        Colors::BLUE
    );
    assert!(has(&s, from_blue, Keywords::HEXPROOF_FROM_MONOCOLORED));
    resolves(&t, &mut s, &SPEAR, None);
    assert!(!s.derived(from_blue).keywords.hexproof_from_quality());
}

/// A creature with lethal damage marked survives while it is indestructible, and dies at the
/// next state-based check once it loses indestructible (see [CR 704.5g]): "If a creature has
/// toughness greater than 0, it has damage marked on it, and the total damage marked on it is
/// greater than or equal to its toughness, that creature has been dealt lethal damage and is
/// destroyed."
///
/// [CR 704.5g]: https://yawgatog.com/resources/magic-rules/#R7045g
#[test]
fn lethal_damage_destroys_it_once_it_loses_indestructible() {
    let (t, mut s) = game();
    let myr = enters(&t, &mut s, Seat::P1, "Test Myr");
    s.board().set_damage(myr, 1);
    state_based_actions(&t, &mut s);
    assert_eq!(s.object(myr).zone(), Zone::Battlefield);
    resolves(&t, &mut s, &SPEAR, None);
    state_based_actions(&t, &mut s);
    assert_eq!(s.object(myr).zone(), Zone::Graveyard);
}

/// "Until end of turn" ends in the cleanup step (see [CR 514.2]): the creature has hexproof
/// and indestructible again.
///
/// [CR 514.2]: https://yawgatog.com/resources/magic-rules/#R5142
#[test]
fn the_loss_ends_with_the_turn() {
    let (t, mut s) = game();
    let warded = enters(&t, &mut s, Seat::P1, "Test Warded");
    let myr = enters(&t, &mut s, Seat::P1, "Test Myr");
    resolves(&t, &mut s, &SPEAR, None);
    assert!(!has(&s, warded, Keywords::HEXPROOF));
    s.expire(Duration::EndOfTurn);
    refresh(&t, &mut s);
    assert!(has(&s, warded, Keywords::HEXPROOF));
    assert!(has(&s, myr, Keywords::INDESTRUCTIBLE));
}

/// Archetype of Courage: its controller's creatures have first strike, and an opponent's
/// creature loses its printed first strike and keeps its other keywords.
#[test]
fn archetype_gives_first_strike_and_takes_it_from_opponents() {
    let (t, mut s) = game();
    let theirs = enters(&t, &mut s, Seat::P1, "Test Duelist");
    let mine = enters(&t, &mut s, Seat::P0, "Test Myr");
    let archetype = enters(&t, &mut s, Seat::P0, "Test Archetype");
    assert!(has(&s, mine, Keywords::FIRST_STRIKE));
    assert!(has(&s, archetype, Keywords::FIRST_STRIKE));
    assert!(!has(&s, theirs, Keywords::FIRST_STRIKE));
    assert!(has(&s, theirs, Keywords::FLYING));
}

/// A grant of first strike with a later timestamp than Archetype's still does nothing: the
/// "can't" effect takes precedence (see [CR 101.2]). The creature entered after Archetype,
/// which affects it all the same.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
#[test]
fn a_later_grant_does_nothing_under_cant_have() {
    let (t, mut s) = game();
    enters(&t, &mut s, Seat::P0, "Test Archetype");
    let theirs = enters(&t, &mut s, Seat::P1, "Test Myr");
    resolves(&t, &mut s, &SWIFTNESS, Some(theirs));
    assert!(!has(&s, theirs, Keywords::FIRST_STRIKE));
}

/// The spell resolves while the opponent's Archetype forbids first strike. Removing
/// Archetype cannot make the spell grant first strike later in the turn (see [CR 113.11]).
///
/// [CR 113.11]: https://yawgatog.com/resources/magic-rules/#R11311
#[test]
fn a_forbidden_grant_does_not_start_when_archetype_leaves() {
    let (t, mut s) = game();
    let mine = enters(&t, &mut s, Seat::P0, "Test Myr");
    let archetype = enters(&t, &mut s, Seat::P1, "Test Archetype");
    resolves(&t, &mut s, &SWIFTNESS, Some(mine));
    assert!(!has(&s, mine, Keywords::FIRST_STRIKE));
    s.move_object(&mut Sink::off(), archetype, Zone::Graveyard, Place::Top)
        .unwrap();
    refresh(&t, &mut s);
    assert!(!has(&s, mine, Keywords::FIRST_STRIKE));
    s.expire(Duration::EndOfTurn);
    refresh(&t, &mut s);
    assert!(!has(&s, mine, Keywords::FIRST_STRIKE));
}

/// Only one creature is forbidden first strike. Both keep the other keyword and the
/// power bonus, and the allowed grant lasts even after the static ability ends.
#[test]
fn a_group_grant_keeps_the_parts_each_creature_can_gain() {
    let (t, mut s) = game();
    let mine = enters(&t, &mut s, Seat::P0, "Test Myr");
    let theirs = enters(&t, &mut s, Seat::P1, "Test Myr");
    let archetype = enters(&t, &mut s, Seat::P1, "Test Archetype");
    resolves(&t, &mut s, &RALLY, None);
    s.move_object(&mut Sink::off(), archetype, Zone::Graveyard, Place::Top)
        .unwrap();
    refresh(&t, &mut s);
    assert!(!has(&s, mine, Keywords::FIRST_STRIKE));
    assert!(has(&s, theirs, Keywords::FIRST_STRIKE));
    for slot in [mine, theirs] {
        assert!(has(&s, slot, Keywords::FLYING));
        assert_eq!(s.power(&t, slot), 1);
    }
    s.expire(Duration::EndOfTurn);
    refresh(&t, &mut s);
    assert!(!has(&s, theirs, Keywords::FIRST_STRIKE));
    assert!(!has(&s, mine, Keywords::FLYING));
}

/// A first strike counter (see [CR 122.1b]) grants first strike in layer 6 like any other
/// grant, so it does nothing under the "can't have" either; the counter stays.
///
/// [CR 122.1b]: https://yawgatog.com/resources/magic-rules/#R1221b
#[test]
fn a_first_strike_counter_does_nothing_under_cant_have() {
    let (t, mut s) = game();
    let theirs = enters(&t, &mut s, Seat::P1, "Test Myr");
    enters(&t, &mut s, Seat::P0, "Test Archetype");
    resolves(&t, &mut s, &FIRST_STRIKE_COUNTER, Some(theirs));
    assert_eq!(s.counters_of(theirs, CounterKind::FirstStrike), 1);
    assert!(!has(&s, theirs, Keywords::FIRST_STRIKE));
}

/// Once Archetype leaves the battlefield, its effects end, and the opponent's creature has its
/// printed first strike again.
#[test]
fn first_strike_returns_when_archetype_leaves() {
    let (t, mut s) = game();
    let duelist = enters(&t, &mut s, Seat::P1, "Test Duelist");
    let archetype = enters(&t, &mut s, Seat::P0, "Test Archetype");
    assert!(!has(&s, duelist, Keywords::FIRST_STRIKE));
    s.move_object(&mut Sink::off(), archetype, Zone::Graveyard, Place::Top)
        .unwrap();
    refresh(&t, &mut s);
    assert!(has(&s, duelist, Keywords::FIRST_STRIKE));
}
