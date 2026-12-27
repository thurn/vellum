// Generated from the card store by `just card header`: notes go below the end marker.
//! Far {1}{U}
//! Instant
//!
//! Return target creature to its owner's hand.
//! Fuse (You may cast one or both halves of this card from your hand.)
//!
//! Away {2}{B}
//! Instant
//!
//! Target player sacrifices a creature of their choice.
//! Fuse (You may cast one or both halves of this card from your hand.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const fn sacrifices(player: Players) -> Effect {
    sacrifice_chosen(player, Filter::Types(Types::CREATURE), 1)
}
const FAR: Face = Printed::Far
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&return_to_hand(target()))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])]);
const AWAY: Face = Printed::Away.abilities(&[Ability::spell()
    .target(&TargetSpec::player())
    .effect(&sacrifices(target_player()))]);

pub static CARD: CardDef = card_with_shape(
    Card::FarAway,
    PrintedShape::Far,
    &[
        FAR,
        AWAY,
        Face::fused(
            Card::FarAway,
            &FAR,
            &AWAY,
            &[Ability::spell()
                .targeting(&[TargetSpec::creature(), TargetSpec::player()])
                .effect(&sequence(&[
                    return_to_hand(target()),
                    sacrifices(nth_target_player(1)),
                ]))],
        ),
    ],
);
