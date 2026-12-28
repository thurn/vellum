// Generated from the card store by `just card header`: notes go below the end marker.
//! Rimefeather Owl {5}{U}{U}
//! Snow Creature — Bird, */*
//!
//! Flying
//! Rimefeather Owl's power and toughness are each equal to the number of snow permanents on the
//! battlefield.
//! {1}{S}: Put an ice counter on target permanent.
//! Permanents with ice counters on them are snow.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RimefeatherOwl
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&permanents(Filter::Supertypes(Supertypes::SNOW))),
                &Amount::Count(&permanents(Filter::Supertypes(Supertypes::SNOW))),
            )],
        }),
        Ability::activated(Cost::mana(mana("{1}{S}")))
            .target(&TargetSpec::permanent(Filter::Any))
            .effect(&add_counters(target(), CounterKind::Ice, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::WithCounter(Some(CounterKind::Ice))),
            condition: None,
            modifications: &[Modification::AddSupertypes(Supertypes::SNOW)],
        }),
    ])
    .card();
