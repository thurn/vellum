// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigiled Sword of Valeron {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+0, has vigilance, and is a Knight in addition to its other types.
//! Whenever equipped creature attacks, create a 2/2 white Knight creature token with vigilance
//! that's attacking.
//! Equip {3}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sigiled Sword of Valeron
static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::SigiledSwordOfValeron
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::VIGILANCE),
                Modification::AddSubtype(Subtype::Knight),
            ],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&create_tokens_arriving(
            you(),
            &KNIGHT,
            Amount::Fixed(1),
            Arrival {
                tapped: false,
                ..Arrival::attacking(each_opponent())
            },
        )),
        Ability::equip(mana("{3}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&KNIGHT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
