// Generated from the card store by `just card header`: notes go below the end marker.
//! Test of Loyalty {B}
//! Sorcery
//!
//! Choose one —
//! • Plain, Simple Garak — Exile target card from a graveyard. Draw a card.
//! • Of the Obsidian Order — Return target creature card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 0a38e51898ec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TestOfLoyalty
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[exile(target()), draw(you(), 1)]),
            &[TargetSpec::one(TargetKind::GraveyardCard, Filter::Any)],
        )
        .costed(ManaCost::NONE, Some("Plain, Simple Garak")),
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )],
        )
        .costed(ManaCost::NONE, Some("Of the Obsidian Order")),
    ]))])
    .card();
