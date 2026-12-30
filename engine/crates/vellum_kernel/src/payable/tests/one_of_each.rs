//! One permanent of each of several kinds, sacrificed as one part of a cost.

use super::*;

/// "Sacrifice a Swamp and a Forest" is one part of an activated ability's cost, which takes both
/// together, beside the ability's own sacrifice too. Two parts that each sacrifice a permanent could
/// take the same one, and the ability's effect can't name which kind a permanent stood for.
#[test]
fn an_ability_sacrifices_one_of_each_of_several_kinds_as_one_part() {
    static EACH: CostPart = CostPart::sacrifice_one_of_each(&[CREATURE, Filter::Token]);
    static ALONE: &[CostPart] = &[CostPart::TAP, EACH];
    static WITH_ITSELF: &[CostPart] = &[CostPart::SACRIFICE, EACH];
    static APART: &[CostPart] = &[SACRIFICE_A_CREATURE, CostPart::sacrifice(Filter::Token)];
    static RETURNS_ITSELF: &[CostPart] = &[CostPart::RETURN_THIS, EACH];
    static POWERS: Effect = gains(Amount::Power(SACRIFICED));
    let of = |parts| ability(&activated(Cost::of_parts(parts)));
    assert_eq!(of(ALONE), Ok(()));
    assert_eq!(of(WITH_ITSELF), Ok(()));
    assert_eq!(
        of(RETURNS_ITSELF),
        Err(Unpayable::Part(CostPart::RETURN_THIS))
    );
    assert_eq!(of(APART), Err(Unpayable::Part(APART[1])));
    let named = activated(Cost::of_parts(ALONE)).effect(&POWERS);
    assert_eq!(ability(&named), Err(Unpayable::Named));
    assert!(!supports(&EACH, CostContext::Spell));
}
