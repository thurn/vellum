// Generated from the card store by `just card header`: notes go below the end marker.
//! Tsabo Tavoc {5}{B}{R}
//! Legendary Creature — Phyrexian Horror, 7/4
//!
//! First strike, protection from legendary creatures
//! {B}{B}, {T}: Destroy target legendary creature. It can't be regenerated.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "This creature has protection from legendary creatures."
static PROTECTION: LayerSpec = LayerSpec {
    affected: this(),
    condition: None,
    modifications: &[Modification::AddProtection(Protection::From(&Filter::All(
        &[
            Filter::Types(Types::CREATURE),
            Filter::Supertypes(Supertypes::LEGENDARY),
        ],
    )))],
};

pub static CARD: CardDef = Printed::TsaboTavoc
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::static_ability(&PROTECTION),
        Ability::activated(Cost::of(mana("{B}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]),
            ))
            .effect(&destroy_without_regeneration(target())),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
