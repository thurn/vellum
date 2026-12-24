// Generated from the card store by `just card header`: notes go below the end marker.
//! Scroll of Griselbrand {1}
//! Artifact
//!
//! {1}, Sacrifice this artifact: Target opponent discards a card. If you control a Demon, that
//! player loses 3 life.
// End of the generated card header.
// Provisional (unread d70cb4b1c2ef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScrollOfGriselbrand
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                discard(target_player(), 1),
                if_then(
                    Condition::Compare(
                        Amount::Count(&permanents(Filter::All(&[
                            Filter::Subtype(Subtype::Demon),
                            Filter::Whose(&Players::You),
                            Filter::InZone(Zone::Battlefield),
                        ]))),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                    &lose_life(target_player(), 3),
                ),
            ])),
    ])
    .card();
