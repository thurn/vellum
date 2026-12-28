// Generated from the card store by `just card header`: notes go below the end marker.
//! Soratami Cloud Chariot {5}
//! Artifact
//!
//! {2}: Target creature you control gains flying until end of turn.
//! {2}: Prevent all combat damage that would be dealt to and dealt by target creature you control
//! this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURE: TargetSpec = TargetSpec::permanent(creature_you_control());

pub static CARD: CardDef = Printed::SoratamiCloudChariot
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}")))
            .target(&YOUR_CREATURE)
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{2}")))
            .target(&YOUR_CREATURE)
            .effect(&prevent_all_combat_damage(target(), PreventSide::ToAndBy)),
    ])
    .card();
