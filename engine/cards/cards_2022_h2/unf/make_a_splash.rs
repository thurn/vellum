// Generated from the card store by `just card header`: notes go below the end marker.
//! Make a _____ Splash {2}{U}
//! Enchantment
//!
//! Flash
//! When this enchantment enters, you may put a name sticker on it.
//! Whenever you put a sticker on this enchantment, tap up to X target creatures, where X is the
//! number of u's in name stickers on this enchantment.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LETTERS_U: Amount = Amount::NameStickers {
    on: Some(&this()),
    metric: NameMetric::Letter(b'U'),
};

pub static CARD: CardDef = Printed::MakeASplash
    .keywords(Keywords::FLASH)
    .abilities(&[
        when_enters(&may_put_sticker_of(StickerKind::Name, this())),
        Ability::triggered(&Trigger::STICKERED)
            .target(&TargetSpec::up_to_amount(
                &LETTERS_U,
                TargetKind::Permanent,
                creature(),
            ))
            .effect(&Effect::Tap(target())),
    ])
    .card();
