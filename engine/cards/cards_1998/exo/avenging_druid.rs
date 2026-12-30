// Generated from the card store by `just card header`: notes go below the end marker.
//! Avenging Druid {2}{G}
//! Creature — Human Druid, 1/3
//!
//! Whenever this creature deals damage to an opponent, you may reveal cards from the top of your
//! library until you reveal a land card. If you do, put that card onto the battlefield and put all
//! other cards revealed this way into your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvengingDruid
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT).effect(&may(
            you(),
            &reveal_until_then(
                you(),
                Filter::Types(Types::LAND),
                &Revealed {
                    found: PutTo::Battlefield { tapped: false },
                    rest: LibraryRest::Graveyard,
                    matches: 1,
                },
            ),
        )),
    ])
    .card();
