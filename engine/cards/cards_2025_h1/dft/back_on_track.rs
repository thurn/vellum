// Generated from the card store by `just card header`: notes go below the end marker.
//! Back on Track {4}{B}
//! Sorcery
//!
//! Return target creature or Vehicle card from your graveyard to the battlefield. Create a 1/1
//! colorless Pilot creature token with "This token saddles Mounts and crews Vehicles as though its
//! power were 2 greater."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::PILOT;

pub static CARD: CardDef = Printed::BackOnTrack
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::AnyOf(&[creature(), Filter::Subtype(Subtype::Vehicle)]),
            yours(),
        ])))
        .effect(&sequence(&[
            return_to_battlefield(target()),
            create_tokens(you(), &PILOT, 1),
        ]))])
    .card()
    .creating(&[&PILOT]);
