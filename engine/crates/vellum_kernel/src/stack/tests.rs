//! Tests of the stack's records.

use super::*;
use vellum_card::SpecIx;

/// A target comes out as what it went in as, and never as the other.
#[test]
fn a_target_is_an_object_or_a_player() {
    let spec = SpecIx::new(1);
    let object = ObjectRef {
        slot: crate::ids::Slot::new(1),
        incarnation: 1,
    };
    let chosen: Target = Target::object(spec, object);
    assert_eq!((chosen.spec(), chosen.as_object()), (spec, Some(object)));
    assert_eq!(chosen.as_player(), None);
    let chosen: Target = Target::player(spec, Seat::P1);
    assert_eq!((chosen.spec(), chosen.as_player()), (spec, Some(Seat::P1)));
    assert_eq!((chosen.as_object(), chosen.as_ability()), (None, None));
    let chosen: Target = Target::ability(spec, 1);
    assert_eq!(
        (chosen.spec(), chosen.as_ability()),
        (spec, Some(AbilityTarget::At(1)))
    );
    assert_eq!((chosen.as_object(), chosen.as_player()), (None, None));
}

/// When an entry leaves from below the top, a target that named it is gone, one that
/// named a place above it moves down one, and one below it or not an ability stays.
#[test]
fn a_removal_below_an_ability_target_repairs_it() {
    let spec = SpecIx::new(0);
    let at = |place| Target::<Small>::ability(spec, place);
    assert_eq!(
        at(2).after_removal(2).as_ability(),
        Some(AbilityTarget::Gone)
    );
    assert_eq!(at(3).after_removal(1), at(2));
    assert_eq!(at(1).after_removal(2), at(1));
    let gone = at(2).after_removal(2);
    assert_eq!(gone.after_removal(0), gone);
    let player = Target::<Small>::player(spec, Seat::P0);
    assert_eq!(player.after_removal(0), player);
}

/// Targets are placed in the order they were chosen, and a set of places holds what was
/// put in it.
#[test]
fn places_count_the_targets_in_the_order_chosen() {
    let targets: [Target; 3] = [
        Target::player(SpecIx::new(0), Seat::P0),
        Target::player(SpecIx::new(0), Seat::P1),
        Target::player(SpecIx::new(1), Seat::P0),
    ];
    let places: Vec<TargetPlace> = placed(&targets).map(|(place, _)| place).collect();
    assert_eq!(
        places,
        [TargetPlace::FIRST, TargetPlace::new(1), TargetPlace::new(2)]
    );
    let mut set = TargetPlaces::<Small>::default();
    assert!(set.is_empty() && size_of::<TargetPlaces>() == 1);
    set.insert(places[2]);
    assert!(set.contains(places[2]) && !set.contains(places[0]) && !set.is_empty());
}

/// An ability carries each kind of counter its event put once, through a change of layout too, and
/// the kinds of an ability that is gone are forgotten.
#[test]
fn an_ability_carries_each_kind_of_counter_once() {
    use crate::relayout::Relayout as _;
    use vellum_card::CounterKind::{Lifelink, PlusOne, Stun};
    let mut s: State<Small> = State::empty(crate::profile::Profile::EXACT);
    let info = TriggerInfo::new(None, Seat::P0, 3);
    let info = s.carry_counter_kind(info, PlusOne).unwrap();
    let info = s.carry_counter_kind(info, Lifelink).unwrap();
    assert_eq!(s.carry_counter_kind(info, PlusOne), Ok(info));
    assert_eq!(s.carried_objects.len(), 2);
    assert_eq!(info.amount, 3);
    let other = s
        .carry_counter_kind(TriggerInfo::new(None, Seat::P1, 1), Stun)
        .unwrap();
    assert_ne!(info.subject, other.subject);
    assert!(s.carries_counter_kind(info, Lifelink) && !s.carries_counter_kind(info, Stun));
    assert!(s.carried_group(info).is_empty(), "a kind is no object");
    let large: State<crate::layout::Large> = s.widen();
    assert!(large.carries_counter_kind(info.relayout(), PlusOne));
    assert!(!large.carries_counter_kind(other.relayout(), PlusOne));
    s.forget_unnamed_carried_objects();
    assert!(s.carried_objects.is_empty());
}

/// Two activations on the stack keep a group each of the permanents that their costs tapped, with
/// the same members in a layout with more seats, and a group goes with its activation.
#[test]
fn each_activation_keeps_the_permanents_its_cost_tapped() {
    use crate::relayout::Relayout as _;
    use vellum_card::{
        Ability, Amount, Cost, CostAction, CostPart, Effect, Filter, Objects, Players, Zone,
    };
    const SHARING: Objects = Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::SharesCreatureTypeWithObjects(&Objects::Paid(CostAction::Tap)),
    };
    let ability = Ability::activated(Cost::part(&const { CostPart::tap_n(Filter::Any, 2) }))
        .effect(
            &const {
                Effect::GainLife {
                    player: Players::You,
                    amount: Amount::Count(&SHARING),
                }
            },
        );
    let slots = |s: &State<Small>, info| -> Vec<usize> {
        s.each_carried(info).map(|r| r.slot.index()).collect()
    };
    let mut s: State<Small> = State::empty(crate::profile::Profile::EXACT);
    for tapped in [[1, 2], [2, 3]] {
        let of = AbilityRef::default();
        let entry = StackEntry::new(StackItem::Activated {
            of,
            paid: None,
            modes: vellum_card::ModePicks::default(),
        });
        s.stack.push(entry).unwrap();
        let tapped = tapped.map(crate::ids::Slot::new);
        s.record_paid_group(tapped.into_iter().collect()).unwrap();
    }
    let info = |s: &State<Small>, at: usize| s.stack.as_slice()[at].paid_info(&ability);
    let (first, second) = (info(&s, 0), info(&s, 1));
    s.forget_unnamed_carried_objects();
    assert_eq!(slots(&s, first), [1, 2]);
    assert_eq!(slots(&s, second), [2, 3]);
    let large: State<crate::layout::Large> = s.widen();
    let wide = large.stack.as_slice()[1].paid_info(&ability);
    assert_eq!(wide, second.relayout());
    assert_eq!(large.each_carried(wide).count(), 2);
    s.stack.pop();
    s.forget_unnamed_carried_objects();
    assert_eq!(slots(&s, first), [1, 2]);
    assert!(slots(&s, second).is_empty());
}
