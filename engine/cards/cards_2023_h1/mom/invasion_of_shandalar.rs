// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Shandalar {3}{G}{G}
//! Battle — Siege, defense 4
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, return up to three target permanent cards from your graveyard to your
//! hand.
//!
//! Leyline Surge
//! Enchantment
//!
//! At the beginning of your upkeep, you may put a permanent card from your hand onto the
//! battlefield.
// End of the generated card header.
// Provisional (unread 0809201783d1, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfShandalar,
    PrintedShape::InvasionOfShandalar,
    &[
        Printed::InvasionOfShandalar.abilities(&[
            Ability::siege(),
            Ability::triggered(&Trigger::ENTERS)
                .target(&TargetSpec::up_to(
                    3,
                    TargetKind::GraveyardCard,
                    Filter::All(&[
                        Filter::Types(Types::PERMANENT),
                        Filter::Whose(&Players::You),
                    ]),
                ))
                .effect(&return_to_hand(target())),
        ]),
        Printed::LeylineSurge.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::You,
        ))
        .effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::PERMANENT)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
        ]))]),
    ],
);
