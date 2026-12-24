// Generated from the card store by `just card header`: notes go below the end marker.
//! Down {3}{B}
//! Sorcery
//!
//! Target player discards two cards.
//! Fuse (You may cast one or both halves of this card from your hand.)
//!
//! Dirty {2}{G}
//! Sorcery
//!
//! Return target card from your graveyard to your hand.
//! Fuse (You may cast one or both halves of this card from your hand.)
// End of the generated card header.
// Provisional (unread 621d2d702b30, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::DownDirty,
    PrintedShape::Down,
    &[
        Printed::Down.abilities(&[Ability::spell()
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 2))]),
        Printed::Dirty.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Whose(&Players::You),
            ))
            .effect(&return_to_hand(target()))]),
        Face::fused(
            Card::DownDirty,
            &Printed::Down.abilities(&[Ability::spell()
                .target(&TargetSpec::player())
                .effect(&discard(target_player(), 2))]),
            &Printed::Dirty.abilities(&[Ability::spell()
                .target(&TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::Whose(&Players::You),
                ))
                .effect(&return_to_hand(target()))]),
            &[Ability::spell()
                .targeting(&[
                    TargetSpec::player(),
                    TargetSpec::one(TargetKind::GraveyardCard, Filter::Whose(&Players::You)),
                ])
                .effect(&sequence(&[
                    discard(target_player(), 2),
                    return_to_hand(nth_target(1)),
                ]))],
        ),
    ],
);
