// Generated from the card store by `just card header`: notes go below the end marker.
//! Cabal Surgeon {2}{B}{B}
//! Creature — Human Minion, 2/1
//!
//! {2}{B}{B}, {T}, Exile two cards from your graveyard: Return target creature card from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (unread 4147489d4e45, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CabalSurgeon
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{B}{B}"),
        &[
            CostPart::TAP,
            CostPart::exile(2, Zone::Graveyard, Filter::Any),
        ],
    ))
    .target(&TargetSpec::one(
        TargetKind::GraveyardCard,
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    ))
    .effect(&return_to_hand(target()))])
    .card();
