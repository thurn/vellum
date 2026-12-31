// Generated from the card store by `just card header`: notes go below the end marker.
//! Remove Enchantments {W}
//! Instant
//!
//! Return to your hand all enchantments you both own and control, all Auras you own attached to
//! permanents you control, and all Auras you own attached to attacking creatures your opponents
//! control. Then destroy all other enchantments you control, all other Auras attached to permanents
//! you control, and all other Auras attached to attacking creatures your opponents control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENCHANTMENT_YOU_CONTROL: Filter = Filter::All(&[
    Filter::Types(Types::ENCHANTMENT),
    Filter::Whose(&Players::You),
]);

const AURA_ON_YOURS: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Aura),
    Filter::AttachedTo(&permanents(Filter::Whose(&Players::You))),
]);

const AURA_ON_THEIR_ATTACKER: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Aura),
    Filter::AttachedTo(&permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Attacking,
        Filter::Whose(&Players::EachOpponent),
    ]))),
]);

pub static CARD: CardDef = Printed::RemoveEnchantments
    .abilities(&[Ability::spell().effect(&sequence(&[
        return_to_hand(permanents(Filter::All(&[
            Filter::Owned(&Players::You),
            Filter::AnyOf(&[
                ENCHANTMENT_YOU_CONTROL,
                AURA_ON_YOURS,
                AURA_ON_THEIR_ATTACKER,
            ]),
        ]))),
        destroy(permanents(Filter::AnyOf(&[
            ENCHANTMENT_YOU_CONTROL,
            AURA_ON_YOURS,
            AURA_ON_THEIR_ATTACKER,
        ]))),
    ]))])
    .card();
