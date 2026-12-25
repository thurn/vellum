// Generated from the card store by `just card header`: notes go below the end marker.
//! Tenacious Tomeseeker {2}{U}
//! Creature — Human Knight, 3/2
//!
//! Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
//! When this creature enters, if it was bargained, return target instant or sorcery card from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TenaciousTomeseeker
    .abilities(&[when_enters(&return_to_hand(target()))
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            instant_or_sorcery(),
            yours(),
        ])))
        .only_if(&Condition::Paid(CastingKind::Bargain))])
    .casting(&[CastingOption::Bargain])
    .card();
