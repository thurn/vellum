// Generated from the card store by `just card header`: notes go below the end marker.
//! Samut, Voice of Dissent {3}{R}{G}
//! Legendary Creature — Human Warrior, 3/4
//!
//! Flash
//! Double strike, vigilance, haste
//! Other creatures you control have haste.
//! {W}, {T}: Untap another target creature.
// End of the generated card header.
// Provisional (unread ae025fc23be8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SamutVoiceOfDissent
    .keywords(
        Keywords::DOUBLE_STRIKE
            .union(Keywords::FLASH)
            .union(Keywords::HASTE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&Effect::Untap(target())),
    ])
    .card();
