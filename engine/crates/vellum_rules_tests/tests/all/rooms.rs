//! Rooms (CR 709.5): what a permanent has with each set of doors unlocked, and what of it stays
//! the same as a door is unlocked, tested with test-only cards.

use vellum_card::definition::{Door, doors, halves};
use vellum_card::effect::build::gain_life;
use vellum_card::{
    Ability, ActionSet, AlsoPays, CardDef, Cost, Effect, Face, Filter, Governed, LayerSpec,
    ManaColor, ManaCost, ManaRestriction, ManaSet, Modification, ObjectAbility, Objects, Players,
    RuleChange, Subtype, Subtypes, Types, When, Words, ZoneSet,
};
use vellum_kernel::filter::Evaluate as _;

use super::LAND;
use super::cast::{Game, index_of};
use crate::facade::card::FaceIx;
use crate::facade::ids::Slot;
use crate::facade::state::{Duration, Memo, Zone};
use crate::facade::{CardTable, Opt, Profile};

const W: ManaCost = ManaCost::new(0, [1, 0, 0, 0, 0, 0]);
const ONE_W: ManaCost = ManaCost::new(1, [1, 0, 0, 0, 0, 0]);

static GAIN_ONE: Effect = gain_life(Players::You, 1);
static GAIN_TWO: Effect = gain_life(Players::You, 2);

const HALF: Face = Face::EMPTY
    .types(Types::ENCHANTMENT)
    .subtypes(Subtypes::of(&[Subtype::Room]));

/// "When you unlock this door, you gain 1 life." and "{0}: You gain 1 life. Activate only once
/// each turn." // the same with 2 life.
static ROOM: CardDef = vellum_card::definition::room(&doors(
    "Test Hall // Test Attic",
    &halves(
        HALF.named("Test Hall").cost(W).abilities(&[
            vellum_card::phrases::when_unlocked(&GAIN_ONE),
            Ability::activated(Cost::mana(ManaCost::NONE))
                .effect(&GAIN_ONE)
                .once_each_turn(),
        ]),
        HALF.named("Test Attic").cost(ONE_W).abilities(&[
            vellum_card::phrases::when_unlocked(&GAIN_TWO),
            Ability::activated(Cost::mana(ManaCost::NONE))
                .effect(&GAIN_TWO)
                .once_each_turn(),
        ]),
    ),
));

/// An enchantment with no abilities.
static BLANK: CardDef = vellum_card::card(
    "Test Blank Enchantment",
    &[Face::EMPTY.types(Types::ENCHANTMENT).cost(W)],
);

/// "All enchantments lose all abilities."
static SILENCE: CardDef = vellum_card::card(
    "Test Silence",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .cost(W)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::ENCHANTMENT),
            },
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        })])],
);

static FOR_DOORS: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[]),
    from: ZoneSet::ALL,
    also: AlsoPays::SpecialActions(ActionSet::UNLOCK_DOOR),
    rider: None,
};
static FOR_SPELLS: ManaRestriction = ManaRestriction {
    also: AlsoPays::Nothing,
    cast: Filter::Any,
    ..FOR_DOORS
};

/// "For each {W} in a cost, you may pay 2 life rather than pay that mana."
static LIFE_FOR_WHITE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::LifeForMana(ManaColor::White),
    when: When::AsUsual,
};
static ZEALOT: CardDef = vellum_card::card(
    "Test Zealot",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .cost(W)
        .abilities(&[Ability::rule_change(&LIFE_FOR_WHITE)])],
);

/// "{T}: Add {W}. Spend this mana only to unlock doors."
static KEY: CardDef = vellum_card::card(
    "Test Key",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(
            &[Ability::tap_for_mana(ManaSet::one(ManaColor::White)).spent_only(&FOR_DOORS)],
        )],
);

/// "{T}: Add {W}. Spend this mana only to cast spells."
static SPELL_SOURCE: CardDef = vellum_card::card(
    "Test Spell Source",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::White)).spent_only(&FOR_SPELLS)
        ])],
);

static CARDS: CardTable =
    CardTable::new(&[&LAND, &ROOM, &BLANK, &SILENCE, &KEY, &SPELL_SOURCE, &ZEALOT]);

fn game() -> Game {
    let mut g = Game::with(
        &CARDS,
        &[
            (20, LAND.name),
            (4, ROOM.name),
            (2, BLANK.name),
            (2, SILENCE.name),
            (2, KEY.name),
            (2, SPELL_SOURCE.name),
            (2, ZEALOT.name),
        ],
        Profile::EXACT,
    );
    let me = g.me;
    g.main(me);
    g
}

/// A Room of the first player's on the battlefield with the face `up`.
fn room(g: &mut Game, up: FaceIx) -> Slot {
    let slot = g.give(g.me, ROOM.name, Zone::Battlefield);
    g.s.board().set_face(slot, up);
    slot
}

fn lands(g: &mut Game, n: usize) {
    for _ in 0..n {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
}

fn unlock(slot: Slot, door: Door) -> Opt {
    Opt::Unlock { slot, door }
}

fn activate(slot: Slot, index: u8) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(index),
    }
}

fn offers(g: &mut Game, option: Opt) -> bool {
    index_of(&g.current(), option).is_some()
}

fn life(g: &Game) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(g.me).life())
}

/// CR 709.5: "As long as this permanent doesn't have the 'left half unlocked' designation, it
/// doesn't have the name, mana cost, or rules text of this object's left half".
#[test]
fn a_room_on_the_battlefield_has_the_names_and_mana_value_of_its_unlocked_doors() {
    let mut g = game();
    let slot = room(&mut g, FaceIx::LOCKED);
    let named = |g: &Game| ["Test Hall", "Test Attic"].map(|name| g.s.has_name(&g.t, slot, name));
    for (up, names, mana_value) in [
        (FaceIx::LOCKED, [false, false], 0),
        (FaceIx::FRONT, [true, false], 1),
        (FaceIx::BACK, [false, true], 2),
        (FaceIx::FUSED, [true, true], 3),
    ] {
        g.s.board().set_face(slot, up);
        g.current();
        assert_eq!(named(&g), names, "{up:?}");
        assert_eq!(g.s.mana_value(&g.t, slot), mana_value, "{up:?}");
        assert!(g.s.has_subtype(&g.t, slot, Subtype::Room), "{up:?}");
    }
}

/// "That doesn't have the same name as another permanent you control" of two copies of one Room
/// (CR 201.2a): "Two or more objects have the same name if they have at least one name in common,
/// even if one or more of those objects have additional names."
#[test]
fn a_room_shares_a_name_with_a_copy_that_has_a_door_of_its_own_unlocked() {
    let mut g = game();
    let (one, other) = (room(&mut g, FaceIx::FRONT), room(&mut g, FaceIx::BACK));
    let shared = |g: &Game, slot| {
        Filter::SharesNameWithAnother(&Filter::Whose(&Players::You)).matches(
            &g.s,
            &g.t,
            slot,
            g.me,
            &Words::NONE,
        )
    };
    for (left, right, share) in [
        (FaceIx::FRONT, FaceIx::BACK, false),
        (FaceIx::FRONT, FaceIx::FRONT, true),
        (FaceIx::FUSED, FaceIx::BACK, true),
        (FaceIx::FRONT, FaceIx::FUSED, true),
        // A Room with neither door unlocked has no name.
        (FaceIx::LOCKED, FaceIx::FUSED, false),
        (FaceIx::LOCKED, FaceIx::LOCKED, false),
    ] {
        g.s.board().set_face(one, left);
        g.s.board().set_face(other, right);
        g.current();
        assert_eq!(shared(&g, one), share, "{left:?} {right:?}");
        assert_eq!(shared(&g, other), share, "{left:?} {right:?}");
    }
}

/// CR 709.4: "In every zone except the stack, the characteristics of a split card are those of
/// its two halves combined."
#[test]
fn a_room_card_in_a_hand_has_both_names_and_the_mana_value_of_both_halves() {
    let mut g = game();
    let slot = g.give(g.me, ROOM.name, Zone::Hand);
    assert!(g.s.has_name(&g.t, slot, "Test Hall"));
    assert!(g.s.has_name(&g.t, slot, "Test Attic"));
    assert_eq!(g.s.mana_value(&g.t, slot), 3);
}

/// The right half's abilities move behind the left half's as the left door is unlocked, so the
/// use of one this turn is remembered at its new place, and the left half's is unused.
#[test]
fn a_limited_ability_used_stays_used_as_the_other_door_is_unlocked() {
    let mut g = game();
    lands(&mut g, 1);
    let slot = room(&mut g, FaceIx::BACK);
    g.pick(activate(slot, 1));
    g.pass_both();
    assert!(!offers(&mut g, activate(slot, 1)));
    g.pick(unlock(slot, Door::Left));
    g.pass_both();
    assert_eq!(g.s.object(slot).face(), FaceIx::FUSED);
    assert!(offers(&mut g, activate(slot, 1)), "the left half's");
    assert!(!offers(&mut g, activate(slot, 3)), "the right half's");
}

/// CR 709.5h: only the ability of the door that was unlocked triggers.
#[test]
fn unlocking_a_door_triggers_only_its_own_ability() {
    let mut g = game();
    lands(&mut g, 3);
    let slot = room(&mut g, FaceIx::LOCKED);
    let before = life(&g);
    g.pick(unlock(slot, Door::Right));
    assert_eq!(g.s.stack().len(), 1);
    g.pass_both();
    assert_eq!(life(&g), before + 2);
    g.pick(unlock(slot, Door::Left));
    assert_eq!(g.s.stack().len(), 1);
    g.pass_both();
    assert_eq!(life(&g), before + 3);
    assert!(!offers(&mut g, unlock(slot, Door::Left)), "it is unlocked");
}

/// Being locked is no ability a permanent can lose: a Room that lost all abilities can still be
/// unlocked, and its trigger does not happen.
#[test]
fn a_room_that_lost_its_abilities_is_unlocked_and_triggers_nothing() {
    let mut g = game();
    lands(&mut g, 1);
    g.give(g.me, SILENCE.name, Zone::Battlefield);
    let slot = room(&mut g, FaceIx::LOCKED);
    g.pick(unlock(slot, Door::Left));
    assert_eq!(g.s.object(slot).face(), FaceIx::FRONT);
    assert!(g.s.stack().is_empty());
}

/// CR 709.5e: "any time they have priority and the stack is empty during a main phase of their
/// turn", for a cost they can pay.
#[test]
fn a_door_is_unlocked_only_in_its_controllers_main_phase_for_mana_they_have() {
    let mut g = game();
    let slot = room(&mut g, FaceIx::LOCKED);
    assert!(!offers(&mut g, unlock(slot, Door::Left)), "no mana");
    lands(&mut g, 1);
    assert!(offers(&mut g, unlock(slot, Door::Left)));
    assert!(!offers(&mut g, unlock(slot, Door::Right)), "one mana short");
    g.at(g.me, vellum_card::TurnStep::Upkeep);
    assert!(!offers(&mut g, unlock(slot, Door::Left)), "no main phase");
    g.main(g.them);
    g.s.board().set_priority(g.me);
    assert!(!offers(&mut g, unlock(slot, Door::Left)), "another turn");
}

/// CR 106.6: "Some spells or abilities that produce mana restrict how that mana can be spent".
#[test]
fn mana_kept_for_doors_pays_an_unlock_cost_and_mana_kept_for_spells_does_not() {
    let mut g = game();
    let slot = room(&mut g, FaceIx::LOCKED);
    g.give(g.me, SPELL_SOURCE.name, Zone::Battlefield);
    assert!(!offers(&mut g, unlock(slot, Door::Left)));
    let blank = g.give(g.me, BLANK.name, Zone::Hand);
    assert!(g.offers_cast(blank));
    let key = g.give(g.me, KEY.name, Zone::Battlefield);
    g.pick(unlock(slot, Door::Left));
    assert!(g.s.object(key).is_tapped());
    assert_eq!(g.s.object(slot).face(), FaceIx::FRONT);
}

/// CR 709.5b: the designations are no copiable values, so a Room under a copy effect keeps its
/// own, and has the doors it unlocked meanwhile once the effect ends.
#[test]
fn a_room_that_was_a_copy_returns_to_its_own_doors() {
    let mut g = game();
    lands(&mut g, 2);
    let slot = room(&mut g, FaceIx::FRONT);
    let other = room(&mut g, FaceIx::FUSED);
    let blank = g.give(g.me, BLANK.name, Zone::Battlefield);
    let source = g.s.copiable(blank).record(&g.t).0;
    let permanent = g.s.permanent_at(slot).unwrap();
    let become_copy = |g: &mut Game, of: Slot| {
        let values = g.s.copiable(of);
        g.s.become_copy(&g.t, source, permanent, values, Duration::EndOfTurn)
            .unwrap();
        g.current();
    };
    become_copy(&mut g, blank);
    assert_eq!(g.s.room_face(&g.t, slot), None);
    become_copy(&mut g, other);
    assert_eq!(g.s.room_face(&g.t, slot), Some(FaceIx::FRONT));
    g.pick(unlock(slot, Door::Right));
    g.pass_both();
    g.s.expire(Duration::EndOfTurn);
    g.current();
    assert_eq!(g.s.room_face(&g.t, slot), Some(FaceIx::FUSED));
    assert!(
        !g.s.memos(slot)
            .iter()
            .any(|memo| matches!(memo, Memo::Doors(_)))
    );
}

/// CR 709.5d: a Room turned face up was not cast as either half since it became a permanent.
#[test]
fn a_face_down_room_turned_face_up_has_both_doors_locked() {
    let mut g = game();
    let slot = room(&mut g, FaceIx::DOWN);
    assert_eq!(g.s.room_face(&g.t, slot), None);
    let permanent = g.s.permanent_at(slot).unwrap();
    g.s.turn_face_up(&g.t, permanent);
    assert_eq!(g.s.room_face(&g.t, slot), Some(FaceIx::LOCKED));
}

/// A rule that lets life pay for {W} pays for an unlock cost, a special action's (see CR 116.2m):
/// the player is asked how many symbols where the lands could pay too, and not where only life can.
#[test]
fn life_pays_for_a_symbol_of_an_unlock_cost() {
    let mut g = game();
    let slot = room(&mut g, FaceIx::FRONT);
    g.give(g.me, "Test Zealot", Zone::Battlefield);
    let before = life(&g);
    assert!(!offers(&mut g, unlock(slot, Door::Right)));
    lands(&mut g, 1);
    g.pick(unlock(slot, Door::Right));
    assert_eq!(life(&g), before - 2);
    assert!(!offers(&mut g, unlock(slot, Door::Right)));

    let mut g = game();
    let slot = room(&mut g, FaceIx::FRONT);
    g.give(g.me, "Test Zealot", Zone::Battlefield);
    lands(&mut g, 2);
    g.pick(unlock(slot, Door::Right));
    let d = g.decide();
    assert_eq!(d.prompt.purpose, vellum_card::Purpose::PhyrexianCost);
    assert_eq!((d.len(), d.prompt.count, d.prompt.most), (2, 1, 1));
    g.pick(Opt::Number(0));
    assert_eq!(life(&g), before);
    assert!(!offers(&mut g, unlock(slot, Door::Right)));
}
