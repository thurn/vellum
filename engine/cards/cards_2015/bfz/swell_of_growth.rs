// Generated from the card store by `just card header`: notes go below the end marker.
//! Swell of Growth {1}{G}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn. You may put a land card from your hand onto the
//! battlefield.
// End of the generated card header.
// Provisional (unread 7d4b88b16d14, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwellOfGrowth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
            ]),
        ]))])
    .card();
