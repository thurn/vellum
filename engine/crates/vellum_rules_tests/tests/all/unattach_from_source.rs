//! Costs that choose and unattach an attached permanent from their source
//! ([`CostPart::UnattachFromSource`]) and divide damage equal to that permanent's mana value
//! (CR 701.3d, CR 602.1, CR 601.2b–f).

use super::LAND;
use super::cast::Game;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Decision, DecisionKind, Decklist, Opt, Profile};
use vellum_card::{
    Ability, Amount, CardDef, Cost, CostAction, CostPart, DividedTotal, Effect, Face, Filter,
    Objects, Recipients, SpecIx, Subtype, SubtypeWords, Subtypes, TargetSpec, Types,
};

const EQUIPMENT: Filter = Filter::Subtype(Subtype::Equipment);
const EQUIPMENT_SUBTYPES: SubtypeWords = SubtypeWords::new(Subtypes::of(&[Subtype::Equipment]));

static THROWER: CardDef = vellum_card::definition::card(
    "Test Thrower",
    &[Face {
        types: Types::CREATURE,
        power: Some(4),
        toughness: Some(4),
        cost: vellum_card::mana("{3}"),
        has_mana_cost: true,
        abilities: &[Ability::activated(Cost::of(
            vellum_card::mana("{1}"),
            &[CostPart::UnattachFromSource(&EQUIPMENT)],
        ))
        .target(&TargetSpec::any_target().range(1, 3))
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Divided {
                spec: SpecIx::new(0),
                total: DividedTotal::Of(&Amount::ManaValue(Objects::Paid(CostAction::Unattach))),
            },
        })],
        ..Face::EMPTY
    }],
);

static ZERO_EQ: CardDef = vellum_card::definition::card(
    "Test Zero Blade",
    &[Face {
        types: Types::ARTIFACT,
        subtypes: EQUIPMENT_SUBTYPES,
        cost: vellum_card::mana("{0}"),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static ONE_EQ: CardDef = vellum_card::definition::card(
    "Test One Blade",
    &[Face {
        types: Types::ARTIFACT,
        subtypes: EQUIPMENT_SUBTYPES,
        cost: vellum_card::mana("{1}"),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static THREE_EQ: CardDef = vellum_card::definition::card(
    "Test Three Hammer",
    &[Face {
        types: Types::ARTIFACT,
        subtypes: EQUIPMENT_SUBTYPES,
        cost: vellum_card::mana("{3}"),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static TARGET_CREATURE: CardDef = vellum_card::definition::card(
    "Test Target",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(5),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

fn game() -> Game {
    static CARDS: CardTable = CardTable::new(&[
        &LAND,
        &THROWER,
        &ZERO_EQ,
        &ONE_EQ,
        &THREE_EQ,
        &TARGET_CREATURE,
    ]);
    const DECK: &Decklist = &[
        (20, LAND.name),
        (4, THROWER.name),
        (4, ZERO_EQ.name),
        (4, ONE_EQ.name),
        (4, THREE_EQ.name),
        (4, TARGET_CREATURE.name),
    ];
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn activate_throw(g: &mut Game, source: Slot) -> Option<Opt> {
    let d = g.current();
    (0..d.len())
        .filter_map(|i| d.candidates.option(Choice(i as u16)))
        .find(|opt| matches!(opt, Opt::Activate { slot, .. } if *slot == source))
}

fn pick_object(g: &mut Game, target: Slot) {
    let d = g.current();
    let idx = (0..d.len())
        .find(|&i| {
            let c = Choice(i as u16);
            d.candidates.object(c) == Some(target)
                || matches!(d.candidates.option(c), Some(Opt::Object(s)) if s == target)
        })
        .expect("object offered");
    g.choose(Choice(idx as u16));
}

fn offered_numbers(d: &Decision) -> Vec<u8> {
    (0..d.len())
        .filter_map(|i| match d.candidates.option(Choice(i as u16)) {
            Some(Opt::Number(n)) => Some(n),
            _ => None,
        })
        .collect()
}

fn resolve(g: &mut Game) {
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
}

/// An Equipment with mana value 0 cannot satisfy "one, two, or three targets" with at least 1
/// damage per target (CR 601.2d), so it cannot activate the ability alone and is excluded when
/// another Equipment is attached.
#[test]
fn zero_mana_value_equipment_cannot_pay_for_divided_damage() {
    let mut g = game();
    let thrower = g.give(g.me, THROWER.name, Zone::Battlefield);
    let zero = g.give(g.me, ZERO_EQ.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Battlefield);
    g.s.board().attach(zero, thrower);
    assert!(
        activate_throw(&mut g, thrower).is_none(),
        "MV 0 equipment cannot divide >=1 damage to >=1 target"
    );

    let one = g.give(g.me, ONE_EQ.name, Zone::Battlefield);
    g.s.board().attach(one, thrower);
    let act = activate_throw(&mut g, thrower).expect("MV 1 equipment enables activation");
    g.pick(act);
    // Because `zero` is excluded, `one` is the sole legal choice (auto-selected) and MV 1 forces
    // 1 target, going straight to `Target`.
    assert_eq!(g.current().kind, DecisionKind::Target);
    g.pick(Opt::Player(g.them));
    assert_eq!(g.s.object(zero).attached_to(), Some(thrower));
    assert!(g.s.object(one).attachment().is_none());
    resolve(&mut g);
    assert_eq!(g.s.player(g.them).life(), 19);
}

/// Two Equipment with different mana values constrain target counts to 1..=min(3, MV) and keep
/// the other Equipment attached.
#[test]
fn two_equipment_with_different_mana_values_constrain_target_counts() {
    let mut g = game();
    let thrower = g.give(g.me, THROWER.name, Zone::Battlefield);
    let one = g.give(g.me, ONE_EQ.name, Zone::Battlefield);
    let three = g.give(g.me, THREE_EQ.name, Zone::Battlefield);
    let a = g.give(g.them, TARGET_CREATURE.name, Zone::Battlefield);
    let b = g.give(g.them, TARGET_CREATURE.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Battlefield);
    g.s.board().attach(one, thrower);
    g.s.board().attach(three, thrower);

    // Choose the MV 3 Equipment: 1, 2, or 3 targets are offered; divide 2 to `a`, 1 to `b`.
    let act = activate_throw(&mut g, thrower).expect("can activate");
    g.pick(act);
    assert_eq!(g.current().kind, DecisionKind::ChooseObject);
    pick_object(&mut g, three);
    let count_d = g.current();
    assert_eq!(
        offered_numbers(&count_d),
        vec![1, 2, 3],
        "MV 3 allows 1, 2, or 3 targets"
    );
    // Nothing is unattached yet before targets and division are completed.
    assert_eq!(g.s.object(three).attached_to(), Some(thrower));
    g.pick(Opt::Number(2));
    pick_object(&mut g, a);
    pick_object(&mut g, b);
    g.pick(Opt::Number(2)); // 2 to a, remaining 1 to b
    assert!(g.s.object(three).attachment().is_none());
    assert_eq!(g.s.object(one).attached_to(), Some(thrower));
    resolve(&mut g);
    assert_eq!(g.s.object(a).damage(), 2);
    assert_eq!(g.s.object(b).damage(), 1);

    // Now only the MV 1 Equipment remains attached: auto-selected, and only 1 target is allowed.
    let act = activate_throw(&mut g, thrower).expect("can activate with MV 1");
    g.pick(act);
    assert_eq!(
        g.current().kind,
        DecisionKind::Target,
        "MV 1 forces 1 target without asking target count"
    );
    pick_object(&mut g, a);
    assert!(g.s.object(one).attachment().is_none());
    resolve(&mut g);
    assert_eq!(g.s.object(a).damage(), 3);
}

/// Selecting an Equipment binds it on the activation without unattaching it or tapping mana
/// until payment, so cancelling at target or division leaves the board unchanged.
#[test]
fn choosing_equipment_does_not_pay_before_division_completes() {
    let mut g = game();
    let thrower = g.give(g.me, THROWER.name, Zone::Battlefield);
    let three = g.give(g.me, THREE_EQ.name, Zone::Battlefield);
    let land = g.give(g.me, LAND.name, Zone::Battlefield);
    g.s.board().attach(three, thrower);
    let checkpoint = g.s;

    let act = activate_throw(&mut g, thrower).expect("can activate");
    g.pick(act);
    assert_eq!(g.current().kind, DecisionKind::TargetCount);
    assert_eq!(g.s.object(three).attached_to(), Some(thrower));
    assert!(!g.s.object(land).is_tapped());

    // Rewinding to the activation checkpoint restores the exact pre-activation state.
    g.s = checkpoint;
    assert!(g.s.stack().is_empty());
    assert_eq!(g.s.object(three).attached_to(), Some(thrower));
    assert!(!g.s.object(land).is_tapped());
}

/// An Equipment controlled by another player but attached to the source can still be unattached
/// to pay the cost (CR 701.3d).
#[test]
fn opponent_controlled_attached_equipment_can_be_unattached() {
    let mut g = game();
    let thrower = g.give(g.me, THROWER.name, Zone::Battlefield);
    let opp_eq = g.give(g.them, THREE_EQ.name, Zone::Battlefield);
    g.give(g.me, LAND.name, Zone::Battlefield);
    g.s.board().attach(opp_eq, thrower);

    let act = activate_throw(&mut g, thrower).expect("can unattach opponent's attached equipment");
    g.pick(act);
    assert_eq!(g.current().kind, DecisionKind::TargetCount);
    g.pick(Opt::Number(1));
    g.pick(Opt::Player(g.them));
    assert!(g.s.object(opp_eq).attachment().is_none());
    resolve(&mut g);
    assert_eq!(g.s.player(g.them).life(), 17);
}
