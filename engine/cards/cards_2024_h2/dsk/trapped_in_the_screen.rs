// Generated from the card store by `just card header`: notes go below the end marker.
//! Trapped in the Screen {2}{W}
//! Enchantment
//!
//! Ward {2} (Whenever this enchantment becomes the target of a spell or ability an opponent
//! controls, counter it unless that player pays {2}.)
//! When this enchantment enters, exile target artifact, creature, or enchantment an opponent
//! controls until this enchantment leaves the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrappedInTheScreen
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                    Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                ]),
            ))
            .effect(&exile_until_this_leaves(target())),
    ])
    .card();
