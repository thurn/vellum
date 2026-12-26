//! A target and the creatures its player controls are dealt damage only by an instruction that
//! deals one amount to all of them.

use super::checked;
use crate::ability::Ability;
use crate::check::Malformed;
use crate::effect::build::target_and_their_creatures;
use crate::effect::{Amount, DividedTotal, Effect, Objects, Recipients};
use crate::index::SpecIx;
use crate::target::TargetSpec;

static THEM: Recipients = target_and_their_creatures(SpecIx::new(0));
static ANY: TargetSpec = TargetSpec::any_target();

static DEAL: [Ability; 1] = [Ability::spell().target(&ANY).effect(&Effect::DealDamage {
    to: THEM,
    amount: Amount::Fixed(6),
})];
static UNTARGETED: [Ability; 1] = [Ability::spell().effect(&Effect::DealDamage {
    to: THEM,
    amount: Amount::Fixed(6),
})];
static DIVIDED: [Ability; 1] = [Ability::spell().target(&ANY).effect(&Effect::DealDamage {
    to: THEM,
    amount: Amount::Divided {
        spec: SpecIx::new(0),
        total: DividedTotal::Fixed(6),
    },
})];
static SPLIT: [Ability; 1] = [Ability::spell()
    .target(&ANY)
    .effect(&Effect::DealDamageSplit {
        from: Objects::This,
        parts: &[(THEM, Amount::Fixed(6))],
    })];

#[test]
fn only_one_amount_of_damage_goes_to_a_target_and_its_players_creatures() {
    assert_eq!(checked(&DEAL), Ok(()));
    assert_eq!(checked(&UNTARGETED), Err(Malformed::Target));
    assert_eq!(checked(&DIVIDED), Err(Malformed::Target));
    assert!(matches!(checked(&SPLIT), Err(Malformed::NotYet(_))));
}
