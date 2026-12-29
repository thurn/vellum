// Generated from the card store by `just card header`: notes go below the end marker.
//! Blue Mage's Cane {2}{U}
//! Artifact — Equipment
//!
//! Job select
//! Equipped creature gets +0/+2, is a Wizard in addition to its other types, and has "Whenever this
//! creature attacks, exile up to one target instant or sorcery card from defending player's
//! graveyard. If you do, copy it. You may cast the copy by paying {3} rather than paying its mana
//! cost."
//! Spirit of the Whalaqee — Equip {2}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HERO, job_select};

const FOR_THREE: CastTerms = CastTerms {
    instead: Some(mana("{3}")),
    ..CastTerms::PLAIN
};

pub static CARD: CardDef = Printed::BlueMagesCane
    .abilities(&[
        job_select(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(0, 2),
                Modification::AddSubtype(Subtype::Wizard),
                Modification::grant(0),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .flavor_words(&[FlavorWord::new(2, "Spirit of the Whalaqee")])
    .grants(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                instant_or_sorcery(),
                Filter::Owned(&Players::DefendingPlayer),
            ]),
        ))
        .effect(&sequence(&[
            exile(target()),
            if_then(
                Condition::Did,
                &may_cast_copy_on(you(), those(), &FOR_THREE),
            ),
        ]))])
    .card()
    .creating(&[&HERO]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
