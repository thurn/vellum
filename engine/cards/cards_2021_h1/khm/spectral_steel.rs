// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectral Steel {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2.
//! {1}{W}, Exile this card from your graveyard: Return another target Aura or Equipment card from
//! your graveyard to your hand.
// End of the generated card header.
// Provisional (unread ede9609a9814, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectralSteel
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::activated(Cost::of(
            mana("{1}{W}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .in_graveyard()
        .target(
            &TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Subtype(Subtype::Aura), Filter::Whose(&Players::You)]),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Equipment),
                        Filter::Whose(&Players::You),
                    ]),
                ]),
            )
            .other(),
        )
        .effect(&return_to_hand(target())),
    ])
    .card();
