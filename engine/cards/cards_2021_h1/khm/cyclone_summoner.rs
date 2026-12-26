// Generated from the card store by `just card header`: notes go below the end marker.
//! Cyclone Summoner {5}{U}{U}
//! Creature — Giant Wizard, 7/7
//!
//! When this creature enters, if you cast it from your hand, return all permanents to their owners'
//! hands except for Giants, Wizards, and lands.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CycloneSummoner
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::CastFrom(Objects::This, Zone::Hand))
        .effect(&return_to_hand(permanents(Filter::All(&[
            Filter::Not(&Filter::Subtype(Subtype::Giant)),
            Filter::Not(&Filter::Subtype(Subtype::Wizard)),
            Filter::Not(&Filter::Types(Types::LAND)),
        ]))))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
