// Generated from the card store by `just card header`: notes go below the end marker.
//! The Irencrag {2}
//! Legendary Artifact
//!
//! {T}: Add {C}.
//! Whenever a legendary creature you control enters, you may have The Irencrag become a legendary
//! Equipment artifact named Everflame, Heroes' Legacy. If you do, it gains equip {3} and "Equipped
//! creature gets +3/+3" and loses all other abilities.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheIrencrag
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[
                creature(),
                Filter::Supertypes(Supertypes::LEGENDARY),
                yours(),
            ])),
        ))
        .effect(&may(
            you(),
            &modify(
                this(),
                &[
                    Modification::SetName("Everflame, Heroes' Legacy"),
                    Modification::AddSupertypes(Supertypes::LEGENDARY),
                    Modification::SetTypes(Types::ARTIFACT),
                    Modification::SetSubtype(Subtype::Equipment),
                    Modification::LoseAllAbilities,
                    Modification::grant(0),
                    Modification::grant(1),
                ],
                Duration::Indefinite,
            ),
        )),
    ])
    .grants(&[
        Ability::equip(mana("{3}")),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
