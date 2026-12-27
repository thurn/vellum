//! Where a filter may ask for an Aura other than its source ([`Filter::EnchantedByAnother`]).

use super::*;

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
