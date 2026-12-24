// Generated from the card store by `just card header`: notes go below the end marker.
//! Adelbert Steiner {1}{W}
//! Legendary Creature — Human Knight, 2/1
//!
//! Lifelink
//! Adelbert Steiner gets +1/+1 for each Equipment you control.
// End of the generated card header.
// Provisional (unread a0333c825038, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdelbertSteiner
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Equipment),
                Filter::Whose(&Players::You),
            ]))),
            PtSigns::Plus,
        )],
    })])
    .card();
