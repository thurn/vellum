// Generated from the card store by `just card header`: notes go below the end marker.
//! Tale of Tinúviel {3}{W}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Target creature you control gains indestructible for as long as you control this Saga.
//! II — Return target creature card from your graveyard to the battlefield.
//! III — Up to two target creatures you control each gain lifelink until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TaleOfTinuviel
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::WhileSource(SourceBound::YOU_CONTROL),
            )),
        Ability::chapter(2)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[creature(), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_battlefield(target())),
        Ability::chapter(3)
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::LIFELINK)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
