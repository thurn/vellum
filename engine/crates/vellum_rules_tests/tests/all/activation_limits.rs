//! Boast, exhaust and power-up: activated abilities limited to once each turn after attacking,
//! once for an object's life, and once at a cost its permanent's mana cost reduces the turn it
//! entered.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, index_of};
use super::events::with_game;
use crate::facade::card::ObjectAbility;
use crate::facade::continuous;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::{Duration, Tracker};
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Payment, Profile};
use vellum_card::FaceIx;
use vellum_kernel::mana_memory::Keeps;
use vellum_kernel::memos::AbilityKey;

static RED_LAND: CardDef = card(
    "Test Red Land",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Red))])],
);

/// "Boast — {1}: You gain 1 life."
static BOASTER: CardDef = card(
    "Test Boaster",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 2)
        .abilities(&[Ability::activated(Cost::mana(mana("{1}")))
            .effect(&gain_life(you(), 1))
            .boast()])],
);

/// "Exhaust — {1}: You gain 1 life." and "Exhaust — {T}: Add {W}{W}{W}."
static EXHAUSTER: CardDef = card(
    "Test Exhauster",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::activated(Cost::mana(mana("{1}")))
                .effect(&gain_life(you(), 1))
                .exhaust(),
            Ability::tap_for_mana(ManaSet::of(ManaColor::White, 3)).exhaust(),
        ])],
);

/// "Power-up — {5}{R}: You gain 2 life.", on a {2}{R} creature.
static POWER_UP: CardDef = card(
    "Test Power-Up",
    &[Face::EMPTY
        .cost(mana("{2}{R}"))
        .types(Types::CREATURE)
        .power_toughness(3, 2)
        .abilities(&[Ability::activated(Cost::mana(mana("{5}{R}")))
            .effect(&gain_life(you(), 2))
            .power_up()])],
);

/// "Power-up — {4}{R}: You gain 2 life.", on a {B}{B} creature: black mana the cost lacks
/// reduces its generic mana.
static OFF_COLOR: CardDef = card(
    "Test Off-Color Power-Up",
    &[Face::EMPTY
        .cost(mana("{B}{B}"))
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::activated(Cost::mana(mana("{4}{R}")))
            .effect(&gain_life(you(), 2))
            .power_up()])],
);

/// "{1}: You gain 1 life. Activate only if you have 20 or more life."
static ONLY_IF: CardDef = card(
    "Test Only If",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::mana(mana("{1}")))
            .effect(&gain_life(you(), 1))
            .only_if(&Condition::Compare(
                Amount::Life(Players::You),
                Comparison::AtLeast,
                Amount::Fixed(20),
            ))])],
);

/// "{1}: You gain 1 life. Activate only if you have 20 or more life and only once."
static ONLY_ONCE: CardDef = card(
    "Test Only Once",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::mana(mana("{1}")))
            .effect(&gain_life(you(), 1))
            .only_if(&Condition::Compare(
                Amount::Life(Players::You),
                Comparison::AtLeast,
                Amount::Fixed(20),
            ))
            .activate_only_once()])],
);

/// A creature card with "Exhaust — {T}: Add {W}{W}{W}.", lent from a graveyard.
static EXHAUST_DONOR: CardDef = card(
    "Test Exhaust Donor",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::tap_for_mana(ManaSet::of(ManaColor::White, 3)).exhaust()])],
);

/// "All activated abilities of all creature cards in all graveyards."
static GRAVEYARD_CREATURES: Lent = Lent {
    from: LentFrom::Graveyards(Filter::Types(Types::CREATURE)),
    which: Lends::Activated,
};

/// A creature that has all activated abilities of all creature cards in all graveyards.
static BORROWER: CardDef = card(
    "Test Graveyard Borrower",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(4, 3)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::Lend(&GRAVEYARD_CREATURES)],
        })])],
);

/// "{0}: You gain 1 life. Activate only once each turn.", on a creature.
static ONCE_A: CardDef = card(
    "Test Once A",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::activated(Cost::NONE)
            .effect(&gain_life(you(), 1))
            .once_each_turn()])],
);

/// "{0}: You gain 1 life. Activate no more than twice each turn.", on a creature.
static TWICE: CardDef = card(
    "Test Up To Twice",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::activated(Cost::NONE)
            .effect(&gain_life(you(), 1))
            .activate_twice_each_turn()])],
);

/// "{0}: You gain 2 life. Activate only once each turn.", on a creature with "Mutate {1}", so
/// the game has merged permanents.
static ONCE_B: CardDef = card(
    "Test Once B",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(3, 3)
        .abilities(&[
            Ability::activated(Cost::NONE)
                .effect(&gain_life(you(), 2))
                .once_each_turn(),
            Ability::spell()
                .target(&TargetSpec::permanent(Filter::Types(Types::CREATURE)))
                .effect(&Effect::Mutate(target())),
        ])
        .casting(&[CastingOption::mutate(mana("{1}"), 1)])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &RED_LAND,
    &BOASTER,
    &EXHAUSTER,
    &POWER_UP,
    &OFF_COLOR,
    &ONLY_IF,
    &ONLY_ONCE,
    &EXHAUST_DONOR,
    &BORROWER,
    &ONCE_A,
    &TWICE,
    &ONCE_B,
]);
const DECK: &[(u8, &str)] = &[
    (12, LAND.name),
    (4, RED_LAND.name),
    (2, BOASTER.name),
    (2, EXHAUSTER.name),
    (2, POWER_UP.name),
    (1, OFF_COLOR.name),
    (1, ONLY_IF.name),
    (2, ONLY_ONCE.name),
    (1, EXHAUST_DONOR.name),
    (1, BORROWER.name),
    (1, ONCE_A.name),
    (2, TWICE.name),
    (1, ONCE_B.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// The use memo key of the own ability at `index`.
fn own(index: u8) -> AbilityKey {
    AbilityKey::of(ObjectAbility::own(index))
}

fn refresh(g: &mut Game) {
    continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
}

fn offers_ability(g: &mut Game, slot: Slot, ability: ObjectAbility) -> bool {
    let d = g.current();
    d.kind == DecisionKind::Priority && index_of(&d, Opt::Activate { slot, ability }).is_some()
}

fn activate(slot: Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    }
}

fn offers(g: &mut Game, slot: Slot) -> bool {
    let d = g.current();
    d.kind == DecisionKind::Priority && index_of(&d, activate(slot)).is_some()
}

fn lands(g: &mut Game, white: usize, red: usize) {
    for _ in 0..white {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    for _ in 0..red {
        g.give(g.me, RED_LAND.name, Zone::Battlefield);
    }
}

fn untapped_lands(g: &Game) -> usize {
    g.s.battlefield()
        .iter()
        .filter(|&&slot| {
            g.s.definition_name(&g.t, slot).contains("Land") && !g.s.object(slot).is_tapped()
        })
        .count()
}

fn life(g: &Game) -> i16 {
    g.s.player(g.me).life()
}

/// Activates the first ability of `slot`, pays it, and resolves it.
fn use_it(g: &mut Game, slot: Slot) {
    g.pick(activate(slot));
    g.pass_both();
}

/// From the beginning of combat, declares `attacker` the only attacker and plays on until the
/// active player has priority in `step`.
fn attack_until(g: &mut Game, attacker: Slot, step: TurnStep) {
    g.at(g.me, TurnStep::BeginningOfCombat);
    loop {
        let d = g.decide();
        match d.kind {
            DecisionKind::Attacker => {
                let c = index_of(&d, Opt::attack(attacker)).expect("the attacker offered");
                g.choose(c);
            }
            DecisionKind::Priority if g.s.turn().step() == step && g.s.stack().is_empty() => {
                break;
            }
            _ => g.choose(Choice(0)),
        }
    }
}

fn move_to(g: &mut Game, slot: Slot, zone: Zone) {
    g.s.move_object(&mut Sink::off(), slot, zone, Place::Top)
        .unwrap();
}

#[test]
fn boast_waits_for_its_creature_to_attack_and_then_works_once_each_turn() {
    let mut g = game();
    lands(&mut g, 3, 0);
    let boaster = g.give(g.me, BOASTER.name, Zone::Battlefield);
    assert!(!offers(&mut g, boaster), "it has not attacked");
    attack_until(&mut g, boaster, TurnStep::DeclareAttackers);
    assert!(offers(&mut g, boaster), "declared as an attacker");
    g.at(g.me, TurnStep::CombatDamage);
    assert!(offers(&mut g, boaster), "after combat damage");
    g.at(g.me, TurnStep::End);
    assert!(offers(&mut g, boaster), "in the end step");
    use_it(&mut g, boaster);
    assert_eq!(life(&g), 21);
    assert!(!offers(&mut g, boaster), "only once each turn");
    // An additional combat phase this turn, with mana to spare: the use this turn stands.
    g.give(g.me, LAND.name, Zone::Battlefield);
    g.at(g.me, TurnStep::DeclareAttackers);
    assert!(
        !offers(&mut g, boaster),
        "not again in an additional combat"
    );
    g.s.begin_turn(&g.t).unwrap();
    g.main(g.me);
    assert!(
        !offers(&mut g, boaster),
        "a new turn, and it has not attacked yet"
    );
}

#[test]
fn a_creature_put_onto_the_battlefield_in_combat_never_attacked() {
    let mut g = game();
    lands(&mut g, 2, 0);
    let other = g.give(g.me, BOASTER.name, Zone::Battlefield);
    attack_until(&mut g, other, TurnStep::DeclareBlockers);
    // CR 508.4: a creature put onto the battlefield attacking was never declared as an
    // attacker, so it did not attack for boast.
    let late = g.give(g.me, BOASTER.name, Zone::Battlefield);
    assert!(offers(&mut g, other));
    assert!(!offers(&mut g, late));
}

#[test]
fn boast_and_exhaust_stay_with_the_object_through_a_control_change() {
    let mut g = game();
    g.give(g.them, LAND.name, Zone::Battlefield);
    g.give(g.them, LAND.name, Zone::Battlefield);
    lands(&mut g, 2, 0);
    let boaster = g.give(g.me, BOASTER.name, Zone::Battlefield);
    let exhauster = g.give(g.me, EXHAUSTER.name, Zone::Battlefield);
    use_it(&mut g, exhauster);
    attack_until(&mut g, boaster, TurnStep::End);
    // CR 602.5b: the restriction stays with the object. Their turn's player gains control of
    // a creature that attacked this turn and may boast with it, and of an exhausted artifact,
    // whose exhaust ability stays used.
    let thief = g.give(g.them, BOASTER.name, Zone::Battlefield);
    continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    for slot in [boaster, exhauster] {
        let stolen = g.s.object_ref(slot);
        with_game(&g.t, &mut g.s, &mut g.x, thief, |game, resolution| {
            let stolen = game.state().permanent(stolen).unwrap();
            continuous::gain_control(game, resolution, stolen, Duration::EndOfTurn).unwrap();
        });
        continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    }
    g.at(g.me, TurnStep::End);
    g.s.board().set_priority(g.them);
    let d = g.current();
    assert_eq!(d.player, g.them);
    assert!(
        index_of(&d, activate(boaster)).is_some(),
        "it attacked this turn"
    );
    assert!(
        index_of(&d, activate(exhauster)).is_none(),
        "already exhausted"
    );
}

#[test]
fn exhaust_works_once_for_each_object_and_again_after_it_returns() {
    let mut g = game();
    lands(&mut g, 3, 0);
    let exhauster = g.give(g.me, EXHAUSTER.name, Zone::Battlefield);
    assert!(offers(&mut g, exhauster));
    g.pick(activate(exhauster));
    assert!(
        !offers(&mut g, exhauster),
        "begun to activate: not offered again"
    );
    g.pass_both();
    assert_eq!(life(&g), 21);
    g.s.begin_turn(&g.t).unwrap();
    g.main(g.me);
    assert!(!offers(&mut g, exhauster), "not each turn: only once");
    // CR 400.7: it returns as a new object, which may exhaust again.
    let old = g.s.object_ref(exhauster);
    move_to(&mut g, exhauster, Zone::Hand);
    move_to(&mut g, exhauster, Zone::Battlefield);
    assert!(!g.s.is_current(old));
    assert!(offers(&mut g, exhauster));
}

#[test]
fn the_solver_keeps_an_exhaust_mana_ability_until_nothing_else_pays() {
    let mut g = game();
    lands(&mut g, 1, 0);
    let exhauster = g.give(g.me, EXHAUSTER.name, Zone::Battlefield);
    let only_if = g.give(g.me, ONLY_IF.name, Zone::Battlefield);
    // The land pays {1}: the exhaust mana ability stays unused.
    use_it(&mut g, only_if);
    assert!(!g.s.object(exhauster).is_tapped());
    assert!(!g.s.ability_used_once(exhauster, own(1)));
    g.s.begin_turn(&g.t).unwrap();
    g.main(g.me);
    let land = g.s.battlefield()[0];
    g.s.board().set_tapped(land, true);
    // Only the exhaust mana ability can pay now. It does, once.
    assert_eq!(untapped_lands(&g), 0);
    use_it(&mut g, only_if);
    assert!(g.s.ability_used_once(exhauster, own(1)));
    g.s.begin_turn(&g.t).unwrap();
    g.main(g.me);
    let land = g.s.battlefield()[0];
    g.s.board().set_tapped(land, true);
    // The mana left over from the exhaust mana ability empties.
    g.s.empty_mana_pools(Keeps::default());
    assert!(!offers(&mut g, only_if), "the exhaust mana ability is gone");
}

/// With several lands that could pay, and the exhaust mana ability first on the battlefield,
/// the solver still pays with a land, whatever order it finds the plans in.
#[test]
fn the_solver_prefers_any_land_to_an_exhaust_mana_ability() {
    let mut g = game();
    let exhauster = g.give(g.me, EXHAUSTER.name, Zone::Battlefield);
    lands(&mut g, 3, 0);
    let only_if = g.give(g.me, ONLY_IF.name, Zone::Battlefield);
    use_it(&mut g, only_if);
    assert!(!g.s.ability_used_once(exhauster, own(1)));
    assert_eq!(untapped_lands(&g), 2);
}

#[test]
fn power_up_costs_less_the_turn_its_permanent_entered_and_works_once() {
    let mut g = game();
    lands(&mut g, 2, 1);
    let creature = g.give(g.me, POWER_UP.name, Zone::Battlefield);
    assert!(!offers(&mut g, creature), "{{5}}{{R}} with three lands");
    // It entered this turn: {5}{R} less {2}{R} is {3}.
    let permanent = g.s.permanent_at(creature).unwrap();
    g.s.track(&g.t, Tracker::EnteredThisTurn, permanent);
    assert!(offers(&mut g, creature));
    use_it(&mut g, creature);
    assert_eq!(life(&g), 22);
    assert_eq!(untapped_lands(&g), 0);
    g.s.begin_turn(&g.t).unwrap();
    g.main(g.me);
    lands(&mut g, 3, 0);
    assert!(!offers(&mut g, creature), "only once");
}

#[test]
fn sacrificing_the_source_for_mana_keeps_the_power_up_discount() {
    use super::outlet_payment::SAC_CREATURE;

    static TABLE: CardTable = CardTable::new(&[&LAND, &POWER_UP, &SAC_CREATURE]);
    let mut g = Game::with(
        &TABLE,
        &[(20, LAND.name), (1, POWER_UP.name), (1, SAC_CREATURE.name)],
        Profile::EXACT,
    );
    lands(&mut g, 2, 0);
    g.give(g.me, SAC_CREATURE.name, Zone::Battlefield);
    let creature = g.give(g.me, POWER_UP.name, Zone::Battlefield);
    let permanent = g.s.permanent_at(creature).unwrap();
    g.s.track(&g.t, Tracker::EnteredThisTurn, permanent);

    // The cost is locked at {3} before the creature pays for the last mana (CR 601.2f).
    g.pick(activate(creature));
    g.choose(Choice(0));
    assert_eq!(g.s.object(creature).zone(), Zone::Graveyard);
    assert_eq!(untapped_lands(&g), 0);
    g.pass_both();
    assert_eq!(life(&g), 22);
}

#[test]
fn power_up_costs_its_full_cost_on_a_later_turn() {
    let mut g = game();
    lands(&mut g, 4, 1);
    let creature = g.give(g.me, POWER_UP.name, Zone::Battlefield);
    assert!(!offers(&mut g, creature), "five lands for {{5}}{{R}}");
    g.give(g.me, LAND.name, Zone::Battlefield);
    assert!(offers(&mut g, creature));
    use_it(&mut g, creature);
    assert_eq!(untapped_lands(&g), 0);
}

#[test]
fn colored_mana_the_cost_lacks_reduces_its_generic_mana() {
    let mut g = game();
    lands(&mut g, 2, 1);
    let creature = g.give(g.me, OFF_COLOR.name, Zone::Battlefield);
    let permanent = g.s.permanent_at(creature).unwrap();
    g.s.track(&g.t, Tracker::EnteredThisTurn, permanent);
    // {4}{R} less {B}{B} is {2}{R}.
    use_it(&mut g, creature);
    assert_eq!(life(&g), 22);
    assert_eq!(untapped_lands(&g), 0);
}

#[test]
fn an_activated_ability_is_offered_only_while_its_condition_holds() {
    let mut g = game();
    lands(&mut g, 2, 0);
    let slot = g.give(g.me, ONLY_IF.name, Zone::Battlefield);
    assert!(offers(&mut g, slot));
    g.s.board().set_life(g.me, 19);
    assert!(!offers(&mut g, slot));
}

/// An exhaust mana ability a permanent has from a card in a graveyard is limited as its own
/// would be (see CR 702.177a: "Activate only once."): the solver pays with it once and never
/// again.
#[test]
fn a_lent_exhaust_mana_ability_pays_once() {
    let mut g = game();
    let borrower = g.give(g.me, BORROWER.name, Zone::Battlefield);
    g.give(g.me, EXHAUST_DONOR.name, Zone::Graveyard);
    let only_if = g.give(g.me, ONLY_IF.name, Zone::Battlefield);
    refresh(&mut g);
    let lent = ObjectAbility::Lent(0, 0);
    assert!(
        g.s.abilities(&g.t, borrower)
            .any(|(ability, _)| ability == lent),
        "the borrower has the donor's exhaust mana ability"
    );
    // Only the lent exhaust mana ability can pay {1}.
    use_it(&mut g, only_if);
    assert_eq!(life(&g), 21);
    assert!(g.s.used_once(&g.t, borrower, lent));
    g.s.begin_turn(&g.t).unwrap();
    g.main(g.me);
    g.s.board().set_tapped(borrower, false);
    g.s.empty_mana_pools(Keeps::default());
    assert!(!offers(&mut g, only_if), "the exhaust mana ability is gone");
}

/// A player who pays by hand uses an exhaust mana ability up too (see CR 702.177a).
#[test]
fn an_exhaust_mana_ability_paid_with_by_hand_is_used_up() {
    let profile = Profile {
        payment: Payment::Manual,
        ..Profile::EXACT
    };
    let mut g = Game::with(&CARDS, DECK, profile);
    let exhauster = g.give(g.me, EXHAUSTER.name, Zone::Battlefield);
    let only_if = g.give(g.me, ONLY_IF.name, Zone::Battlefield);
    g.main(g.me);
    g.pick(activate(only_if));
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    g.pass_both();
    assert_eq!(life(&g), 21);
    g.s.board().set_tapped(exhauster, false);
    g.s.empty_mana_pools(Keeps::default());
    assert!(!offers(&mut g, only_if), "the exhaust mana ability is gone");
}

/// A merged permanent has the abilities of each of its cards (see CR 702.140e), and two
/// "Activate only once each turn" abilities at the same index on two of its cards are limited
/// apart: each can be activated once each turn.
#[test]
fn a_merged_permanent_uses_each_cards_once_each_turn_ability_once() {
    let mut g = game();
    let under = g.give(g.me, ONCE_A.name, Zone::Battlefield);
    let top = g.give(g.me, ONCE_B.name, Zone::Hand);
    g.s.board().place(top, Zone::Stack).unwrap();
    let card = g.s.spell(g.s.object_ref(top)).unwrap();
    let onto = g.s.permanent_at(under).unwrap();
    g.s.merge(&mut Sink::off(), card, FaceIx::FRONT, onto, true)
        .unwrap();
    refresh(&mut g);
    let merged =
        g.s.abilities(&g.t, under)
            .map(|(ability, _)| ability)
            .find(|ability| matches!(ability, ObjectAbility::Merged(_, i) if i.get() == 0))
            .expect("the under card's ability");
    let own = ObjectAbility::own(0);
    assert!(offers_ability(&mut g, under, own));
    assert!(offers_ability(&mut g, under, merged));
    g.pick(Opt::Activate {
        slot: under,
        ability: own,
    });
    g.pass_both();
    assert_eq!(life(&g), 22, "the top card's ability");
    assert!(!offers_ability(&mut g, under, own), "once each turn");
    assert!(
        offers_ability(&mut g, under, merged),
        "the under card's ability is not used yet"
    );
    g.pick(Opt::Activate {
        slot: under,
        ability: merged,
    });
    g.pass_both();
    assert_eq!(life(&g), 23, "the under card's ability");
    assert!(!offers_ability(&mut g, under, merged), "once each turn");
    assert!(!offers_ability(&mut g, under, own));
}

#[test]
fn an_ability_activated_only_once_is_used_up_as_it_is_activated() {
    let mut g = game();
    lands(&mut g, 4, 0);
    let first = g.give(g.me, ONLY_ONCE.name, Zone::Battlefield);
    let second = g.give(g.me, ONLY_ONCE.name, Zone::Battlefield);
    g.main(g.me);
    // Two of the same permanent are offered as one of them.
    assert!(offers(&mut g, first));
    g.pick(activate(first));
    assert!(!offers(&mut g, first), "not in response to itself");
    assert!(offers(&mut g, second), "each permanent has its own use");
    g.pass_both();
    assert_eq!(life(&g), 21);
    assert!(!offers(&mut g, first), "not after it resolved");
    g.s.begin_turn(&g.t).unwrap();
    g.main(g.me);
    assert!(!offers(&mut g, first), "nor in a later turn");
    move_to(&mut g, first, Zone::Hand);
    move_to(&mut g, first, Zone::Battlefield);
    assert!(offers(&mut g, first), "a new object may use it");
}

/// Each activation counts as it begins, those of one permanent apart from another's, and the count
/// stays with the permanent as its controller changes (see CR 602.5b).
#[test]
fn an_ability_used_no_more_than_twice_is_used_twice_each_turn() {
    let mut g = game();
    let [first, second] = [(); 2].map(|()| g.give(g.me, TWICE.name, Zone::Battlefield));
    g.pick(activate(first));
    g.pick(activate(first));
    assert!(!offers(&mut g, first), "both are on the stack");
    assert!(offers(&mut g, second));
    g.pass_both();
    g.pass_both();
    assert_eq!(life(&g), 22);
    use_it(&mut g, second);

    let thief = g.give(g.them, BOASTER.name, Zone::Battlefield);
    refresh(&mut g);
    for slot in [first, second] {
        let stolen = g.s.object_ref(slot);
        with_game(&g.t, &mut g.s, &mut g.x, thief, |game, resolution| {
            let stolen = game.state().permanent(stolen).unwrap();
            continuous::gain_control(game, resolution, stolen, Duration::Indefinite).unwrap();
        });
        refresh(&mut g);
    }
    g.s.board().set_priority(g.them);
    assert!(!offers(&mut g, first), "used twice by another player");
    assert!(offers(&mut g, second), "one use is left");
    g.s.begin_turn(&g.t).unwrap();
    g.main(g.them);
    assert!(offers(&mut g, first));
}
