// Generated from the card store by `just card header`: notes go below the end marker.
//! Virtue of Persistence {5}{B}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, put target creature card from a graveyard onto the battlefield
//! under your control.
//!
//! Locthwain Scorn {1}{B}
//! Sorcery — Adventure
//!
//! Target creature gets -3/-3 until end of turn. You gain 2 life.
// End of the generated card header.
// Provisional (unread 338f9bb5d6b6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = card_with_shape(
    Card::VirtueOfPersistence,
    PrintedShape::VirtueOfPersistence,
    &[
        Printed::VirtueOfPersistence.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::You,
        ))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&put_onto_battlefield(&PutOnto {
            objects: target(),
            under: Some(you()),
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }))]),
        Printed::LocthwainScorn.abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(-3, -3)],
                    Duration::EndOfTurn,
                ),
                gain_life(you(), 2),
            ]))]),
    ],
);
