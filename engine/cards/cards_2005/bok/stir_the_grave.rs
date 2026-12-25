// Generated from the card store by `just card header`: notes go below the end marker.
//! Stir the Grave {X}{B}
//! Sorcery
//!
//! Return target creature card with mana value X or less from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread 7c23e364f25e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StirTheGrave
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                mana_value_at_most_x(),
            ]),
        ))
        .effect(&return_to_battlefield(target()))])
    .card();
