// Generated from the card store by `just card header`: notes go below the end marker.
//! Relive the Past {5}{G}{W}
//! Sorcery
//!
//! Return up to one target artifact card, up to one target land card, and up to one target non-Aura
//! enchantment card from your graveyard to the battlefield. They are 5/5 Elemental creatures in
//! addition to their other types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "They are 5/5 Elemental creatures in addition to their other types."
const ELEMENTALS: &[Modification] = &[
    Modification::AddTypes(Types::CREATURE),
    Modification::AddSubtypeWord(vellum_card::SubtypeWord::new(Subtype::Elemental)),
    Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
];

pub static CARD: CardDef = Printed::ReliveThePast
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::ARTIFACT), yours()]),
            ),
            TargetSpec::up_to_one(TargetKind::GraveyardCard, Filter::All(&[land(), yours()])),
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Not(&Filter::Subtype(Subtype::Aura)),
                    yours(),
                ]),
            ),
        ])
        .effect(&put_onto_battlefield(&PutOnto {
            objects: Objects::And(&Objects::And(&target(), &nth_target(1)), &nth_target(2)),
            under: None,
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[],
            changed: ELEMENTALS,
            attacking_if: None,
            counters_if: None,
        }))])
    .card();
