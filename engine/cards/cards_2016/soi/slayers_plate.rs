// Generated from the card store by `just card header`: notes go below the end marker.
//! Slayer's Plate {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +4/+2.
//! Whenever equipped creature dies, if it was a Human, create a 1/1 white Spirit creature token
//! with flying.
//! Equip {3}
// End of the generated card header.
// Provisional (unread 0e18264821b6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Slayer's Plate
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SlayersPlate
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(4, 2)],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .only_if(&Condition::Is(
            Objects::TriggeredOn,
            Filter::Subtype(Subtype::Human),
        ))
        .effect(&create_tokens(you(), &SPIRIT, 1)),
        Ability::equip(mana("{3}")),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&SPIRIT]);
