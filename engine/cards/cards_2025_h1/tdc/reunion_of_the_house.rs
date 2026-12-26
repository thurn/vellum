// Generated from the card store by `just card header`: notes go below the end marker.
//! Reunion of the House {5}{W}{W}
//! Sorcery
//!
//! Return any number of target creature cards with total power 10 or less from your graveyard to
//! the battlefield. Exile Reunion of the House.
// End of the generated card header.
// Provisional (unread 9ec1a50135a9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReunionOfTheHouse
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::up_to(
                u8::MAX,
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .total_at_most(Stat::Power, &Amount::Fixed(10)),
        )
        .effect(&sequence(&[return_to_battlefield(target()), exile(this())]))])
    .card();
