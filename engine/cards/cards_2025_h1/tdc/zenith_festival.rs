// Generated from the card store by `just card header`: notes go below the end marker.
//! Zenith Festival {X}{R}{R}
//! Sorcery
//!
//! Exile the top X cards of your library. You may play them until the end of your next turn.
//! Harmonize {X}{R}{R} (You may cast this card from your graveyard for its harmonize cost. You may
//! tap a creature you control to reduce that cost by an amount of generic mana equal to its power.
//! Then exile this spell.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZenithFestival
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(top_of_library_amount(&you(), &Amount::X)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfYourNextTurn,
            CastTerms::PLAIN.played(),
        ),
    ]))])
    .casting(&[CastingOption::harmonize(mana("{X}{R}{R}"))])
    .card();
