// Generated from the card store by `just card header`: notes go below the end marker.
//! Protection Racket {2}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, repeat the following process for each opponent in turn order.
//! Reveal the top card of your library. That player may pay life equal to that card's mana value.
//! If they do, exile that card. Otherwise, put it into your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The card this pass of the process revealed. One revealed for an earlier opponent has left the
/// library, and is a new object.
const REVEALED: Objects = Objects::RevealedBy(&Players::You);

pub static CARD: CardDef = Printed::ProtectionRacket
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &for_each_player(
                each_opponent(),
                &sequence(&[
                    Effect::Reveal(top_of_library(&you(), 1)),
                    with_saved_count(
                        &Amount::ManaValue(REVEALED),
                        &sequence(&[
                            may_pay_cost(
                                that_player(),
                                Cost::of(mana(""), &[CostPart::LifeFor(&Amount::Carried)]),
                            ),
                            if_else(if_you_do(), &exile(REVEALED), &return_to_hand(REVEALED)),
                        ]),
                    ),
                ]),
            ),
        ),
    ])
    .card();
