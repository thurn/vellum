// Generated from the card store by `just card header`: notes go below the end marker.
//! Tenth District Hero {1}{W}
//! Creature — Human, 2/3
//!
//! {1}{W}, Collect evidence 2: This creature becomes a Human Detective with base power and
//! toughness 4/4 and gains vigilance.
//! {2}{W}, Collect evidence 4: If this creature is a Detective, it becomes a legendary creature
//! named Mileva, the Stalwart, it has base power and toughness 5/5, and it gains "Other creatures
//! you control have indestructible."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Other creatures you control have indestructible."
const OTHERS_INDESTRUCTIBLE: Ability = Ability::static_ability(&LayerSpec {
    affected: Objects::Other(&permanents(creature_you_control())),
    condition: None,
    modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
});

pub static CARD: CardDef = Printed::TenthDistrictHero
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::collect_evidence(2)])).effect(
            &modify(
                this(),
                &[
                    Modification::SetSubtype(Subtype::Human),
                    Modification::AddSubtype(Subtype::Detective),
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                    Modification::AddKeywords(Keywords::VIGILANCE),
                ],
                Duration::Indefinite,
            ),
        ),
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::collect_evidence(4)])).effect(
            &if_then(
                Condition::Is(this(), Filter::Subtype(Subtype::Detective)),
                &modify(
                    this(),
                    &[
                        Modification::AddSupertypes(Supertypes::LEGENDARY),
                        Modification::SetName("Mileva, the Stalwart"),
                        Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
                        Modification::grant(0),
                    ],
                    Duration::Indefinite,
                ),
            ),
        ),
    ])
    .grants(&[OTHERS_INDESTRUCTIBLE])
    .card();
