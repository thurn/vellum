// Generated from the card store by `just card header`: notes go below the end marker.
//! Kindly Ancestor {2}{W}
//! Creature — Spirit, 2/3
//!
//! Lifelink
//! Disturb {1}{W} (You may cast this card from your graveyard transformed for its disturb cost.)
//!
//! Ancestor's Embrace
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has lifelink.
//! If Ancestor's Embrace would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::KindlyAncestor,
    PrintedShape::KindlyAncestor,
    &[
        Printed::KindlyAncestor
            .keywords(Keywords::LIFELINK)
            .casting(&[CastingOption::Disturb(mana("{1}{W}"))]),
        Printed::AncestorsEmbrace
            .abilities(&[
                Ability::spell().target(&TargetSpec::creature()),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::AttachedTo,
                    condition: None,
                    modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
                }),
                Ability::replacing(&Replacement::put_into(
                    &Filter::Named("Ancestor's Embrace"),
                    Zone::Graveyard,
                    Zone::Exile,
                )),
            ])
            .casting(&[CastingOption::Disturb(mana("{1}{W}"))]),
    ],
);
