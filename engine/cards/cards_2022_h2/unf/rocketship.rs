// Generated from the card store by `just card header`: notes go below the end marker.
//! _____ _____ Rocketship {4}
//! Artifact — Vehicle, 2/3
//!
//! Flying
//! When this Vehicle enters, you may put up to two name stickers on it.
//! Whenever this Vehicle attacks, choose a letter. This Vehicle gets +1/+1 until end of turn for
//! each name sticker on it that begins with the chosen letter.
//! Crew 2
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const UP_TO_TWO_NAMES: StickerSpec = StickerSpec {
    limit: 2,
    ..StickerSpec::of(StickerKind::Name)
};

const WITH_LETTER: Amount = Amount::NameStickers {
    on: Some(&this()),
    metric: NameMetric::BeginsChosen,
};

pub static CARD: CardDef = Printed::Rocketship
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&may_put_stickers(this(), &UP_TO_TWO_NAMES, &[])),
        Ability::triggered(&Trigger::ATTACKS).effect(&choose_letter(&[modify(
            this(),
            &[Modification::plus_pt_by(&WITH_LETTER, &WITH_LETTER)],
            Duration::EndOfTurn,
        )])),
        Ability::crew(2),
    ])
    .card();
