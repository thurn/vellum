// Generated from the card store by `just card header`: notes go below the end marker.
//! Obsessive Stitcher {1}{U}{B}
//! Creature — Human Wizard, 0/3
//!
//! {T}: Draw a card, then discard a card.
//! {2}{U}{B}, {T}, Sacrifice this creature: Return target creature card from your graveyard to the
//! battlefield.
// End of the generated card header.
// Provisional (unread f30af41ccf52, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObsessiveStitcher
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::activated(Cost::of(
            mana("{2}{U}{B}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_battlefield(target())),
    ])
    .card();
