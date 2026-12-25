// Generated from the card store by `just card header`: notes go below the end marker.
//! Space Marine Devastator {3}{W}
//! Creature — Astartes Warrior, 3/3
//!
//! Squad {2} (As an additional cost to cast this spell, you may pay {2} any number of times. When
//! this creature enters, create that many tokens that are copies of it.)
//! Grav-cannon — When this creature enters, destroy up to one target artifact or enchantment.
// End of the generated card header.
// Provisional (unread da4706555846, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpaceMarineDevastator
    .abilities(&[
        Ability::SQUAD,
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .flavor_words(&[FlavorWord::new(1, "Grav-cannon")])
    .casting(&[CastingOption::squad(mana("{2}"))])
    .card();
