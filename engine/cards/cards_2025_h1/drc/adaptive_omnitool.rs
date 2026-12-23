// Generated from the card store by `just card header`: notes go below the end marker.
//! Adaptive Omnitool {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1 for each artifact you control.
//! Whenever equipped creature attacks, look at the top six cards of your library. You may reveal an
//! artifact card from among them and put it into your hand. Put the rest on the bottom of your
//! library in a random order.
//! Equip {3}
// End of the generated card header.
// Phase draft d53238cbc302: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdaptiveOmnitool
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
                PtSigns::Plus,
            )],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&dig(
            you(),
            6,
            Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::ARTIFACT))),
            LibraryOrder::Random,
        )),
        Ability::equip(mana("{3}")),
    ])
    .card();
