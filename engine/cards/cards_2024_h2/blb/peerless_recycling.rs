// Generated from the card store by `just card header`: notes go below the end marker.
//! Peerless Recycling {1}{G}
//! Instant
//!
//! Gift a card (You may promise an opponent a gift as you cast this spell. If you do, they draw a
//! card before its other effects.)
//! Return target permanent card from your graveyard to your hand. If the gift was promised, instead
//! return two target permanent cards from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::GIFT_A_CARD;

const YOUR_PERMANENT_CARD: Filter = Filter::All(&[Filter::Types(Types::PERMANENT), yours()]);

pub static CARD: CardDef = Printed::PeerlessRecycling
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::graveyard_card(YOUR_PERMANENT_CARD).unless_paid(CastingKind::Gift),
            TargetSpec::exactly(2, TargetKind::GraveyardCard, YOUR_PERMANENT_CARD)
                .if_paid(CastingKind::Gift),
        ])
        .effect(&sequence(&[
            Effect::gift_promised(&GIFT_A_CARD),
            if_else(
                Condition::Paid(CastingKind::Gift),
                &return_to_hand(nth_target(1)),
                &return_to_hand(target()),
            ),
        ]))])
    .casting(&[CastingOption::Gift])
    .card();
