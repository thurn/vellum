//! The checks of the players a filter names over a set of objects.

use super::*;
use crate::index::TargetIx;

const AIMED: &[TargetSpec] = &[A_PLAYER];

/// Nothing reads whose a permanent is for a targeted player or for an object's controller, so
/// the engine would panic as the effect resolved. The owner of a card is read for a target.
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
        .effect(&all(Filter::Whose(&Players::Target(TargetIx::FIRST))))];
    const CONTROLLER: &[Ability] =
        &[Ability::spell()
            .targeting(AIMED)
            .effect(&all(Filter::Whose(&Players::ControllerOf(
                Objects::Target(TargetIx::FIRST),
            ))))];
    const OWNED: &[Ability] = &[Ability::spell()
        .targeting(AIMED)
        .effect(&all(Filter::Owned(&Players::Target(TargetIx::FIRST))))];
    assert!(matches!(checked(TARGETED), Err(Malformed::NotYet(_))));
    assert!(matches!(checked(CONTROLLER), Err(Malformed::NotYet(_))));
    assert_eq!(checked(OWNED), Ok(()));
}
