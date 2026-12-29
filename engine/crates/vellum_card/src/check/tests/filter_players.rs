//! The checks of the players a filter names over a set of objects.

use super::*;

const AIMED: &[TargetSpec] = &[A_PLAYER];

/// Nothing reads whose a permanent is for a targeted player, nor for an object's controller in a
/// static ability. A resolution reads the owner of a card for a target and the permanents
/// controlled by an object's controller.
#[test]
fn a_set_of_objects_refuses_players_nothing_reads() {
    const fn all(filter: Filter) -> Effect {
        destroy(Objects::All {
            zone: Zone::Battlefield,
            filter,
        })
    }
    const TARGETED: &[Ability] = &[Ability::spell()
        .targeting(AIMED)
        .effect(&all(Filter::Whose(&target_player())))];
    const CONTROLLER: &[Ability] = &[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&all(Filter::Whose(&Players::ControllerOf(target()))))];
    const STATIC_CONTROLLER: &[Ability] = &[Ability::static_ability(&LayerSpec {
        affected: Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Whose(&Players::ControllerOf(Objects::AttachedTo)),
        },
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })];
    const OWNED: &[Ability] = &[Ability::spell()
        .targeting(AIMED)
        .effect(&all(Filter::Owned(&target_player())))];
    assert!(matches!(checked(TARGETED), Err(Malformed::NotYet(_))));
    assert_eq!(checked(CONTROLLER), Ok(()));
    assert!(matches!(
        checked(STATIC_CONTROLLER),
        Err(Malformed::NotYet(_))
    ));
    assert_eq!(checked(OWNED), Ok(()));
}
