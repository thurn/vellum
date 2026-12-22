// Generated from the card store by `just card header`: notes go below the end marker.
//! Samut, Voice of Dissent {3}{R}{G}
//! Legendary Creature — Human Warrior, 3/4
//!
//! Flash
//! Double strike, vigilance, haste
//! Other creatures you control have haste.
//! {W}, {T}: Untap another target creature.
// End of the generated card header.
// Phase draft ae025fc23be8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
