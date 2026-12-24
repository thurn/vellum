// Generated from the card store by `just card header`: notes go below the end marker.
//! Fungal Rebirth {2}{G}
//! Instant
//!
//! Return target permanent card from your graveyard to your hand. If a creature died this turn,
//! create two 1/1 green Saproling creature tokens.
// End of the generated card header.
// Provisional (unread 674d1092b70b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Fungal Rebirth
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::FungalRebirth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            if_then(
                Condition::Compare(
                    Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &create_tokens(you(), &SAPROLING, 2),
            ),
        ]))])
    .card()
    .creating(&[&SAPROLING]);
