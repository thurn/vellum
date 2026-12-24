// Generated from the card store by `just card header`: notes go below the end marker.
//! Starry-Eyed Skyrider {2}{W}
//! Creature — Human Scout, 1/3
//!
//! Flying
//! Whenever this creature attacks, another target creature you control gains flying until end of
//! turn.
//! Attacking tokens you control have flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarryEyedSkyrider
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::permanent(creature_you_control()).other())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[Filter::Attacking, Filter::Token, yours()])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
    ])
    .card();
