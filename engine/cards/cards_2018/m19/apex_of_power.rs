// Generated from the card store by `just card header`: notes go below the end marker.
//! Apex of Power {7}{R}{R}{R}
//! Sorcery
//!
//! Exile the top seven cards of your library. Until end of turn, you may cast spells from among
//! them.
//! If this spell was cast from your hand, add ten mana of any one color.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ApexOfPower
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(top_of_library(&Players::You, 7)),
        permit_cast(you(), those(), Duration::EndOfTurn, CastTerms::PLAIN),
        if_then(
            Condition::CastFrom(Objects::This, Zone::Hand),
            &add_mana_of_one_color(you(), Amount::Fixed(10)),
        ),
    ]))])
    .card();
