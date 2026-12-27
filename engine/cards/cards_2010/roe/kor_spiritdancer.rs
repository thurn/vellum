// Generated from the card store by `just card header`: notes go below the end marker.
//! Kor Spiritdancer {1}{W}
//! Creature — Kor Wizard, 0/2
//!
//! This creature gets +2/+2 for each Aura attached to it.
//! Whenever you cast an Aura spell, you may draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KorSpiritdancer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Times(
                    2,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Aura),
                        Filter::AttachedTo(&Objects::This),
                    ]))),
                ),
                &Amount::Times(
                    2,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Aura),
                        Filter::AttachedTo(&Objects::This),
                    ]))),
                ),
                PtSigns::Plus,
            )],
        }),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Subtype(Subtype::Aura),
        ))
        .effect(&may(you(), &draw(you(), 1))),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
