// Generated from the card store by `just card header`: notes go below the end marker.
//! Murasa Rootgrazer {G}{W}
//! Creature — Beast, 2/3
//!
//! Vigilance
//! {T}: You may put a basic land card from your hand onto the battlefield.
//! {T}: Return target basic land you control to its owner's hand.
// End of the generated card header.
// Provisional (unread 637b22978e1f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MurasaRootgrazer
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(
                    Zone::Hand,
                    &you(),
                    Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Supertypes(Supertypes::BASIC),
                    ]),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
        ])),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
