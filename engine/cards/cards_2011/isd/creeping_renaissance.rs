// Generated from the card store by `just card header`: notes go below the end marker.
//! Creeping Renaissance {3}{G}{G}
//! Sorcery
//!
//! Choose a permanent type. Return all cards of the chosen type from your graveyard to your hand.
//! Flashback {5}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PERMANENT: Filter = Filter::Types(Types::PERMANENT);
const CHOSEN: Filter = Filter::Chosen(ChosenKind::CardType);

pub static CARD: CardDef = Printed::CreepingRenaissance
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_type_among(you(), &PERMANENT),
        return_to_hand(cards_in(Zone::Graveyard, &Players::You, CHOSEN)),
    ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{G}{G}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
