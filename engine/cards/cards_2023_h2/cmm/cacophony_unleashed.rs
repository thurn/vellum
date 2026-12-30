// Generated from the card store by `just card header`: notes go below the end marker.
//! Cacophony Unleashed {5}{B}{B}
//! Enchantment
//!
//! When this enchantment enters, if you cast it, destroy all nonenchantment creatures.
//! Whenever this enchantment or another enchantment you control enters, until end of turn, this
//! enchantment becomes a legendary 6/6 Nightmare God creature with menace and deathtouch. It's
//! still an enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const ENCHANTMENT_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::ThisOr(Filter::All(&[Filter::Types(Types::ENCHANTMENT), yours()])),
);

pub static CARD: CardDef = Printed::CacophonyUnleashed
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Cast(Objects::This))
            .effect(&destroy(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Types(Types::ENCHANTMENT)),
            ])))),
        Ability::triggered(&ENCHANTMENT_ENTERS).effect(&modify(
            this(),
            &[
                Modification::AddSupertypes(Supertypes::LEGENDARY),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Nightmare),
                Modification::AddSubtype(Subtype::God),
                Modification::SetBasePt(&Amount::Fixed(6), &Amount::Fixed(6)),
                Modification::AddKeywords(Keywords::MENACE.union(Keywords::DEATHTOUCH)),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
