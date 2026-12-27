// Generated from the card store by `just card header`: notes go below the end marker.
//! Covenant of Minds {4}{U}
//! Sorcery
//!
//! Reveal the top three cards of your library. Target opponent may choose to put those cards into
//! your hand. If they don't, put those cards into your graveyard and draw five cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CovenantOfMinds
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(top_of_library(&you(), 3)),
            may(target_player(), &return_to_hand(Objects::LookedAt)),
            if_then(
                Condition::Not(&Condition::Did),
                &sequence(&[put_into_graveyard(Objects::LookedAt), draw(you(), 5)]),
            ),
        ]))])
    .card();
