// Generated from the card store by `just card header`: notes go below the end marker.
//! Dancer's Chakrams {3}{W}
//! Artifact — Equipment
//!
//! Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach
//! this to it.)
//! Equipped creature gets +2/+2, has lifelink and "Other commanders you control get +2/+2 and have
//! lifelink," and is a Performer in addition to its other types.
//! Krishna — Equip {3}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HERO, job_select};

pub static CARD: CardDef = Printed::DancersChakrams
    .abilities(&[
        job_select(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::LIFELINK),
                Modification::grant(0),
                Modification::AddSubtype(Subtype::Performer),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(2, "Krishna")])
    .grants(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Commander,
        ]))),
        condition: None,
        modifications: &[
            Modification::ModifyPt(2, 2),
            Modification::AddKeywords(Keywords::LIFELINK),
        ],
    })])
    .card()
    .creating(&[&HERO]);

