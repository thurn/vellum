// Generated from the card store by `just card header`: notes go below the end marker.
//! Covert Technician {2}{U}
//! Artifact Creature — Human Ninja, 2/4
//!
//! Ninjutsu {1}{U} ({1}{U}, Return an unblocked attacker you control to hand: Put this card onto
//! the battlefield from your hand tapped and attacking.)
//! Whenever this creature deals combat damage to a player, you may put an artifact card with mana
//! value less than or equal to that damage from your hand onto the battlefield.
// End of the generated card header.
// Provisional (unread 46251ed2df9e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CovertTechnician
    .abilities(&[
        Ability::ninjutsu(mana("{1}{U}")),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .recipient_first()
            .effect(&sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &you(),
                        Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::stat(
                                Stat::ManaValue,
                                Comparison::AtMost,
                                StatValue::Amount(&Amount::Carried),
                            ),
                        ]),
                    ),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
            ])),
    ])
    .card();
