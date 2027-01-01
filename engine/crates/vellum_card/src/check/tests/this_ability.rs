//! What the check says of "This creature loses this ability".

use super::*;
use crate::effect::build::{modify, target, this};

const LOSES: &[Modification] = &[Modification::LoseThisAbility];

/// Only an activated ability takes itself away, and only from its own permanent.
#[test]
fn only_an_activated_ability_of_the_permanent_loses_itself() {
    const ACTIVATED: &[Ability] =
        &[Ability::activated(Cost::NONE).effect(&modify(this(), LOSES, Duration::Indefinite))];
    const OF_ANOTHER: &[Ability] = &[Ability::activated(Cost::NONE)
        .target(&A_CREATURE)
        .effect(&modify(target(), LOSES, Duration::Indefinite))];
    const TRIGGERED: &[Ability] = &[Ability::triggered(&Trigger::ENTERS).effect(&modify(
        this(),
        LOSES,
        Duration::Indefinite,
    ))];
    const STATIC: &[Ability] = &[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: LOSES,
    })];
    assert_eq!(checked(ACTIVATED), Ok(()));
    for refused in [OF_ANOTHER, TRIGGERED, STATIC] {
        assert_eq!(checked(refused), Err(Malformed::Lost));
    }
}
