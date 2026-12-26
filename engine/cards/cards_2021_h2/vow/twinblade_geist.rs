// Generated from the card store by `just card header`: notes go below the end marker.
//! Twinblade Geist {1}{W}
//! Creature — Spirit Warrior, 1/1
//!
//! Double strike
//! Disturb {2}{W} (You may cast this card from your graveyard transformed for its disturb cost.)
//!
//! Twinblade Invocation
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has double strike.
//! If Twinblade Invocation would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TwinbladeGeist,
    PrintedShape::TwinbladeGeist,
    &[
        Printed::TwinbladeGeist
            .keywords(Keywords::DOUBLE_STRIKE)
            .casting(&[CastingOption::Disturb(mana("{2}{W}"))]),
        Printed::TwinbladeInvocation
            .abilities(&[
                Ability::spell().target(&TargetSpec::creature()),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::AttachedTo,
                    condition: None,
                    modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                }),
                Ability::replacing(&Replacement::put_into(
                    &Filter::Named("Twinblade Invocation"),
                    Zone::Graveyard,
                    Zone::Exile,
                )),
            ])
            .casting(&[CastingOption::Disturb(mana("{2}{W}"))])
            .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])]),
    ],
);
