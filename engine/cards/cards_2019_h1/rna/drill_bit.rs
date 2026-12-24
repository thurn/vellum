// Generated from the card store by `just card header`: notes go below the end marker.
//! Drill Bit {2}{B}
//! Sorcery
//!
//! Spectacle {B} (You may cast this spell for its spectacle cost rather than its mana cost if an
//! opponent lost life this turn.)
//! Target player reveals their hand. You choose a nonland card from it. That player discards that
//! card.
// End of the generated card header.
// Phase draft f6633dfd4e8a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrillBit
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &target_player(), nonland()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            discard_cards(those()),
        ]))])
    .casting(&[CastingOption::keyed(CostKeyword::Spectacle, mana("{B}"))])
    .card();
