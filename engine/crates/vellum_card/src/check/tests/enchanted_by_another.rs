//! Where a filter may compare with its source: an Aura other than it
//! ([`Filter::EnchantedByAnother`]), or a creature type in common
//! ([`Filter::SharesCreatureTypeWithThis`]).

use super::*;
use crate::Subject;

const ANOTHER_AURA: Filter =
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::EnchantedByAnother]);

/// The readers of a target pass the source, so that its own attachment is left out. Nothing passes
/// it for a set of permanents, where the source would count itself.
#[test]
fn only_a_target_may_ask_for_an_aura_other_than_the_source() {
    const ENCHANT: &[Ability] =
        &[Ability::spell().target(&TargetSpec::one(TargetKind::Permanent, ANOTHER_AURA))];
    const EACH: &[Ability] = &[Ability::spell().effect(&destroy(Objects::All {
        zone: Zone::Battlefield,
        filter: ANOTHER_AURA,
    }))];
    const TWO_VALUES: &[Ability] = &[Ability::spell().target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[ANOTHER_AURA, Filter::SharesColorWithThis]),
    ))];
    const CARRIED: &[Ability] = &[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[ANOTHER_AURA, Filter::Whose(&Players::DefendingPlayer)]),
        ))
        .effect(&destroy(target()))];
    assert!(matches!(checked(CARRIED), Err(Malformed::NotYet(_))));
    assert_eq!(checked(ENCHANT), Ok(()));
    assert!(matches!(checked(EACH), Err(Malformed::NotYet(_))));
    assert_eq!(checked(TWO_VALUES), Err(Malformed::TwoStatValues));
}

/// Of the triggers, only the matcher of a cast passes the source. Any other would never trigger,
/// and nothing would say so. Nor may the filter read a second value, since the source takes the
/// place of its X.
#[test]
fn only_a_cast_trigger_may_ask_for_a_creature_type_shared_with_the_source() {
    const CAST: &[Ability] = &[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::SharesCreatureTypeWithThis,
        ]),
    ))
    .effect(&draw(you(), 1))];
    const ENTERS: &[Ability] = &[Ability::triggered(&Trigger {
        subject: Subject::Another(Filter::SharesCreatureTypeWithThis),
        ..Trigger::ENTERS
    })
    .effect(&draw(you(), 1))];
    const TWO_VALUES: &[Ability] = &[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::All(&[
            Filter::SharesColorWithThis,
            Filter::SharesCreatureTypeWithThis,
        ]),
    ))
    .effect(&draw(you(), 1))];
    assert_eq!(checked(CAST), Ok(()));
    assert!(matches!(checked(ENTERS), Err(Malformed::NotYet(_))));
    assert!(checked(TWO_VALUES).is_err());
}
