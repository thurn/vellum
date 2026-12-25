// Generated from the card store by `just card header`: notes go below the end marker.
//! Avacyn's Collar {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0 and has vigilance.
//! Whenever equipped creature dies, if it was a Human, create a 1/1 white Spirit creature token
//! with flying.
//! Equip {2}
// End of the generated card header.
// Provisional (unread bae291c392f0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Avacyn's Collar
static SPIRIT: CardDef = Token::SpiritTokenW.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::AvacynsCollar
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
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
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&SPIRIT]);
