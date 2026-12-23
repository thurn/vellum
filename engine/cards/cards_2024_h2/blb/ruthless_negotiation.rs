// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruthless Negotiation {B}
//! Sorcery
//!
//! Target opponent exiles a card from their hand. If this spell was cast from a graveyard, draw a
//! card.
//! Flashback {4}{B} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::RuthlessNegotiation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            choose(
                target_player(),
                cards_in(Zone::Hand, &target_player(), Filter::Any),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile(those()),
            if_then(
                Condition::CastFrom(Objects::This, Zone::Graveyard),
                &draw(you(), 1),
            ),
        ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{B}"),
        parts: &[],
    }])
    .card();
