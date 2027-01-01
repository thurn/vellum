//! Players named by a condition are dealt damage only by an instruction that deals one amount to
//! all of them ([`Malformed::PlayersWho`]).

use super::checked;
use crate::DamageInstruction;
use crate::ability::Ability;
use crate::check::Malformed;
use crate::effect::{Amount, Comparison, Condition, Effect, Objects, Players, Recipients};

/// "Each player who doesn't have max speed".
static BELOW_MAX: Recipients = Recipients::PlayersWho(
    Players::EachPlayer,
    &Condition::Compare(
        Amount::Speed(Players::You),
        Comparison::LessThan,
        Amount::Fixed(4),
    ),
);

static DEAL: [Ability; 1] = [Ability::spell().effect(&Effect::DealDamage {
    to: BELOW_MAX,
    amount: Amount::Fixed(2),
})];
static SPLIT: [Ability; 1] =
    [
        Ability::spell().effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
            from: Objects::This,
            parts: &[(BELOW_MAX, Amount::Fixed(2))],
        })),
    ];
static FROM: [Ability; 1] =
    [
        Ability::spell().effect(&Effect::Damage(DamageInstruction::DealDamageFrom {
            from: Objects::This,
            to: &BELOW_MAX,
            amount: Amount::Fixed(2),
        })),
    ];

#[test]
fn only_one_amount_of_damage_goes_to_players_named_by_a_condition() {
    assert_eq!(checked(&DEAL), Ok(()));
    assert_eq!(checked(&SPLIT), Err(Malformed::PlayersWho));
    assert_eq!(checked(&FROM), Err(Malformed::PlayersWho));
}
