// Generated from the card store by `just card header`: notes go below the end marker.
//! Harnessed Snubhorn {3}{W}
//! Creature — Dinosaur, 2/5
//!
//! Vigilance
//! Whenever this creature deals combat damage to a player, return target artifact or enchantment
//! card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread e2bc0f37ffb2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarnessedSnubhorn
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                    Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Whose(&Players::You),
                    ]),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
    ])
    .card();
