//! "You may cast this spell as though it had flash if it targets [something]"
//! ([`crate::Face::flash_if_targeting`]).

use super::*;
use crate::{Condition, Recipients, TargetSpec};

/// The rules hold the spell's one target to those that give it flash, so a face with a target it may
/// leave out, or with two, is refused (see CR 601.3b).
#[test]
fn flash_for_a_target_needs_exactly_one_target() {
    const YOURS: &Condition = &Condition::Is(
        Objects::This,
        Filter::Targets {
            what: &Recipients::Permanents(crate::effect::build::permanents(Filter::Whose(
                &Players::You,
            ))),
            only: false,
        },
    );
    const ONE: &[Ability] = &[Ability::spell().target(&TargetSpec::creature())];
    const OPTIONAL: &[Ability] = &[Ability::spell().target(&TargetSpec {
        optional: true,
        ..TargetSpec::creature()
    })];
    const TWO: &[Ability] =
        &[Ability::spell().targeting(&[TargetSpec::creature(), TargetSpec::creature()])];
    let of = |abilities| {
        super::super::casting::conditions(
            &Face {
                flash_if: Some(YOURS),
                abilities,
                ..Face::EMPTY
            },
            true,
        )
    };
    assert_eq!(of(ONE), Ok(()));
    assert_eq!(of(OPTIONAL), Err(Malformed::CastCondition));
    assert_eq!(of(TWO), Err(Malformed::CastCondition));
}
