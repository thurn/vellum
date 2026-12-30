// Generated from the card store by `just card header`: notes go below the end marker.
//! Convenient Target {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, suspect enchanted creature. (It has menace and can't block.)
//! Enchanted creature gets +1/+1.
//! {2}{R}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConvenientTarget
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&Effect::Keyword(&KeywordEffect::Designation(
            DesignationEffect::Suspect(Objects::AttachedTo),
        ))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{2}{R}")))
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .card();
