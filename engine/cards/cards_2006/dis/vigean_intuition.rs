// Generated from the card store by `just card header`: notes go below the end marker.
//! Vigean Intuition {3}{G}{U}
//! Instant
//!
//! Choose a card type, then reveal the top four cards of your library. Put all cards of the chosen
//! type revealed this way into your hand and the rest into your graveyard. (Artifact, battle,
//! creature, enchantment, instant, kindred, land, planeswalker, and sorcery are card types.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEM: Objects = Objects::RevealedBy(&Players::You);
const CHOSEN: Filter = Filter::Chosen(ChosenKind::CardType);

pub static CARD: CardDef = Printed::VigeanIntuition
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::CardType),
        reveal(top_of_library(&Players::You, 4)),
        return_to_hand(matching(&THEM, CHOSEN)),
        Effect::PutIntoGraveyard(matching(&THEM, Filter::Not(&CHOSEN))),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
