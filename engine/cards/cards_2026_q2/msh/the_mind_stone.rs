// Generated from the card store by `just card header`: notes go below the end marker.
//! The Mind Stone {1}{W}
//! Legendary Artifact — Infinity Stone
//!
//! Indestructible
//! {T}: Add {W}.
//! {5}{W}, {T}: Harness The Mind Stone. (Once harnessed, its ∞ ability is active.)
//! ∞ — At the beginning of your end step, exile up to one other target nonland permanent you
//! control, then return that card to the battlefield under its owner's control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheMindStone
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::activated(Cost::of(mana("{5}{W}"), &[CostPart::TAP]))
            .effect(&Effect::Keyword(&KeywordEffect::Harness)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(
                &TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Not(&Filter::Types(Types::LAND)), yours()]),
                )
                .other(),
            )
            .effect(&sequence(&[
                exile(target()),
                put_onto_battlefield(&onto_battlefield(those())),
            ]))
            .infinity(),
    ])
    .card();
