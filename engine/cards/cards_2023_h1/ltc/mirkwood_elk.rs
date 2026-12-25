// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirkwood Elk {5}{G}
//! Creature — Elk, 6/6
//!
//! Trample
//! Whenever this creature enters or attacks, return target Elf card from your graveyard to your
//! hand. You gain life equal to that card's power.
// End of the generated card header.
// Provisional (unread bc11020beb04, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = sequence(&[
    return_to_hand(target()),
    Effect::GainLife {
        player: you(),
        amount: Amount::Power(target()),
    },
]);

pub static CARD: CardDef = Printed::MirkwoodElk
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Subtype(Subtype::Elf), Filter::Whose(&Players::You)]),
            ))
            .effect(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Subtype(Subtype::Elf), Filter::Whose(&Players::You)]),
            ))
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
