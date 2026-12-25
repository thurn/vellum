// Generated from the card store by `just card header`: notes go below the end marker.
//! Revive the Shire {1}{G}
//! Sorcery
//!
//! Return target permanent card from your graveyard to your hand. Create a Food token. (It's an
//! artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (unread 01dfc5266a5d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::ReviveTheShire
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
            create_tokens(you(), &FOOD, 1),
        ]))])
    .card()
    .creating(&[&FOOD]);
