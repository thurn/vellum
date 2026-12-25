// Generated from the card store by `just card header`: notes go below the end marker.
//! Castle Locthwain
//! Land
//!
//! This land enters tapped unless you control a Swamp.
//! {T}: Add {B}.
//! {1}{B}{B}, {T}: Draw a card, then you lose life equal to the number of cards in your hand.
// End of the generated card header.
// Provisional (unread 31bf5978bb83, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CastleLocthwain
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::Subtype(Subtype::Swamp),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::activated(Cost::of(mana("{1}{B}{B}"), &[CostPart::TAP])).effect(&sequence(&[
            draw(you(), 1),
            Effect::LoseLife {
                player: you(),
                amount: Amount::Count(&hand_of(&Players::You)),
            },
        ])),
    ])
    .wordings(&[Wording::of(2).says_you_at(&[1]).joined(&[Join::Then])])
    .card();
