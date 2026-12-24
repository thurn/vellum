// Generated from the card store by `just card header`: notes go below the end marker.
//! Protect {2}{W}
//! Instant
//!
//! Target creature gets +2/+4 until end of turn.
//! Fuse (You may cast one or both halves of this card from your hand.)
//!
//! Serve {1}{U}
//! Instant
//!
//! Target creature gets -6/-0 until end of turn.
//! Fuse (You may cast one or both halves of this card from your hand.)
// End of the generated card header.
// Provisional (unread 17addb50e482, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ProtectServe,
    PrintedShape::Protect,
    &[
        Printed::Protect.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &modify(
                target(),
                &[Modification::ModifyPt(2, 4)],
                Duration::EndOfTurn,
            ),
        )]),
        Printed::Serve.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &modify(
                target(),
                &[Modification::ModifyPt(-6, 0)],
                Duration::EndOfTurn,
            ),
        )]),
        Face::fused(
            Card::ProtectServe,
            &Printed::Protect.abilities(&[Ability::spell()
                .target(&TargetSpec::creature())
                .effect(&modify(
                    target(),
                    &[Modification::ModifyPt(2, 4)],
                    Duration::EndOfTurn,
                ))]),
            &Printed::Serve.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
                &modify(
                    target(),
                    &[Modification::ModifyPt(-6, 0)],
                    Duration::EndOfTurn,
                ),
            )]),
            &[Ability::spell()
                .targeting(&[TargetSpec::creature(), TargetSpec::creature()])
                .effect(&sequence(&[
                    modify(
                        target(),
                        &[Modification::ModifyPt(2, 4)],
                        Duration::EndOfTurn,
                    ),
                    modify(
                        nth_target(1),
                        &[Modification::ModifyPt(-6, 0)],
                        Duration::EndOfTurn,
                    ),
                ]))],
        ),
    ],
);
