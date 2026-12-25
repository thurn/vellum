// Generated from the card store by `just card header`: notes go below the end marker.
//! Vivien's Jaguar {2}{G}
//! Creature — Cat Spirit, 3/2
//!
//! Reach (This creature can block creatures with flying.)
//! {2}{G}: Return this card from your graveyard to your hand. Activate only if you control a Vivien
//! planeswalker.
// End of the generated card header.
// Provisional (unread e39149c33338, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViviensJaguar
    .keywords(Keywords::REACH)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{G}")))
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::Subtype(Subtype::Vivien),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .in_graveyard()
        .effect(&return_to_hand(this()))])
    .card();
