// Generated from the card store by `just card header`: notes go below the end marker.
//! Shepherd of the Cosmos {4}{W}{W}
//! Creature — Angel Warrior, 3/3
//!
//! Flying
//! When this creature enters, return target permanent card with mana value 2 or less from your
//! graveyard to the battlefield.
//! Foretell {3}{W} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (unread 6c1b2bddf4b2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShepherdOfTheCosmos
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(2),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{3}{W}"))])
    .card();
