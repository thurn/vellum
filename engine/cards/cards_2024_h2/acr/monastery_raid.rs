// Generated from the card store by `just card header`: notes go below the end marker.
//! Monastery Raid {2}{R}
//! Sorcery
//!
//! Freerunning {X}{R} (You may cast this spell for its freerunning cost if you dealt combat damage
//! to a player this turn with an Assassin or commander.)
//! Exile the top two cards of your library. If this spell's freerunning cost was paid, exile the
//! top X cards of your library instead. You may play the exiled cards until the end of your next
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MonasteryRaid
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Paid(CastingKind::Freerunning),
        &sequence(&[
            exile(top_of_library_amount(&you(), &Amount::X)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ]),
        &sequence(&[
            exile(top_of_library(&you(), 2)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ]),
    ))])
    .casting(&[CastingOption::keyed(
        CostKeyword::Freerunning,
        mana("{X}{R}"),
    )])
    .card();
