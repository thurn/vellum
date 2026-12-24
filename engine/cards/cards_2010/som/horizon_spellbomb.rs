// Generated from the card store by `just card header`: notes go below the end marker.
//! Horizon Spellbomb {1}
//! Artifact
//!
//! {2}, {T}, Sacrifice this artifact: Search your library for a basic land card, reveal it, put it
//! into your hand, then shuffle.
//! When this artifact is put into a graveyard from the battlefield, you may pay {G}. If you do,
//! draw a card.
// End of the generated card header.
// Provisional (unread 80d4d0895fc7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HorizonSpellbomb
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::RevealToHand,
            ),
        ),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            may_pay(you(), mana("{G}")),
            if_then(if_you_do(), &draw(you(), 1)),
        ])),
    ])
    .card();
