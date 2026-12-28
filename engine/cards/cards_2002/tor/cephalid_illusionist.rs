// Generated from the card store by `just card header`: notes go below the end marker.
//! Cephalid Illusionist {1}{U}
//! Creature — Octopus Wizard, 1/1
//!
//! Whenever this creature becomes the target of a spell or ability, mill three cards.
//! {2}{U}, {T}: Prevent all combat damage that would be dealt to and dealt by target creature you
//! control this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CephalidIllusionist
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY).effect(&mill(you(), 3)),
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&prevent_damage(
                Recipients::Permanents(target()),
                Prevention::All,
                None,
                PreventSide::ToAndBy,
                true,
            )),
    ])
    .card();
