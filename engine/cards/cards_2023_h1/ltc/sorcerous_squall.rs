// Generated from the card store by `just card header`: notes go below the end marker.
//! Sorcerous Squall {6}{U}{U}{U}
//! Sorcery
//!
//! Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
//! Target opponent mills nine cards, then you may cast an instant or sorcery spell from that
//! player's graveyard without paying its mana cost. If that spell would be put into a graveyard,
//! exile it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const THEIR_SPELLS: Objects = cards_in(
    Zone::Graveyard,
    &Players::Target(SpecIx::new(0)),
    Filter::Any,
);

pub static CARD: CardDef = Printed::SorcerousSquall
    .keywords(Keywords::DELVE)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            mill(target_player(), 9),
            may_cast_on(
                you(),
                THEIR_SPELLS,
                &const {
                    CastTerms::FREE
                        .exiled_instead()
                        .spells(const { &instant_or_sorcery() })
                },
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
