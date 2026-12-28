// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitsune Bonesetter {2}{W}
//! Creature — Fox Cleric, 0/1
//!
//! {T}: Prevent the next 3 damage that would be dealt to target creature this turn. Activate only
//! if you have more cards in hand than each opponent.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KitsuneBonesetter
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(&Condition::Compare(
            Amount::Count(&hand_of(&Players::You)),
            Comparison::MoreThan,
            Amount::Most(
                Players::EachOpponent,
                &Amount::Count(&hand_of(&Players::You)),
            ),
        ))
        .target(&TargetSpec::creature())
        .effect(&prevent_next_damage(Recipients::Permanents(target()), 3))])
    .card();
