// Generated from the card store by `just card header`: notes go below the end marker.
//! Fight the _____ Fight {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! When this Aura enters, you may put a name sticker on it. When you do, enchanted creature fights
//! up to one target creature you don't control.
//! Enchanted creature gets +0/+2 for each name sticker on this Aura with eight or more letters.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NAME: StickerSpec = StickerSpec::of(StickerKind::Name);

const LONG_NAMES: Amount = Amount::NameStickers {
    on: Some(&this()),
    metric: NameMetric::AtLeast(8),
};

pub static CARD: CardDef = Printed::FightTheFight
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(creature_you_control())),
        when_enters(&may_put_stickers(
            this(),
            &NAME,
            &[reflexive(Condition::Did, 2)],
        )),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Not(&yours())]),
            ))
            .effect(&fight(Objects::AttachedTo, target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &Amount::Fixed(0),
                &Amount::Times(2, &LONG_NAMES),
            )],
        }),
    ])
    .card();
