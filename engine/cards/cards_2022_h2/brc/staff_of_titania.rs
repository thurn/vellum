// Generated from the card store by `just card header`: notes go below the end marker.
//! Staff of Titania {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +X/+X, where X is the number of Forests you control.
//! Whenever equipped creature attacks, create a 1/1 green Forest Dryad land creature token. (It's
//! affected by summoning sickness.)
//! Equip {3}
// End of the generated card header.
// Provisional (unread 726709d79a0d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Staff of Titania
static FOREST_DRYAD: CardDef = Token::ForestDryadToken.card();

pub static CARD: CardDef = Printed::StaffOfTitania
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Forest),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Forest),
                    Filter::Whose(&Players::You),
                ]))),
                PtSigns::Plus,
            )],
        })
        .where_x(),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&create_tokens(you(), &FOREST_DRYAD, 1)),
        Ability::equip(mana("{3}")),
    ])
    .card()
    .creating(&[&FOREST_DRYAD]);
