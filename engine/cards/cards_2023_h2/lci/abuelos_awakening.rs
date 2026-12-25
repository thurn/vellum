// Generated from the card store by `just card header`: notes go below the end marker.
//! Abuelo's Awakening {X}{3}{W}
//! Sorcery
//!
//! Return target artifact or non-Aura enchantment card from your graveyard to the battlefield with
//! X additional +1/+1 counters on it. It's a 1/1 Spirit creature with flying in addition to its
//! other types.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbuelosAwakening
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Not(&Filter::Subtype(Subtype::Aura)),
                ]),
            ]),
            yours(),
        ])))
        .effect(&put_onto_battlefield(&PutOnto {
            objects: target(),
            under: None,
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[(CounterKind::PlusOne, Amount::X)],
            changed: &[
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Spirit),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
            ],
            attacking_if: None,
            counters_if: None,
        }))])
    .card();
