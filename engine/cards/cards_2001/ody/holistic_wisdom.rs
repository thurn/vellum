// Generated from the card store by `just card header`: notes go below the end marker.
//! Holistic Wisdom {1}{G}{G}
//! Enchantment
//!
//! {2}, Exile a card from your hand: Return target card from your graveyard to your hand if it
//! shares a card type with the card exiled this way. (Artifact, battle, creature, enchantment,
//! kindred, instant, land, planeswalker, and sorcery are card types.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SHARES_A_TYPE: Condition = Condition::Is(
    target(),
    Filter::SharesCardTypeWith(&Objects::Paid(CostAction::Exile)),
);

pub static CARD: CardDef = Printed::HolisticWisdom
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::exile(1, Zone::Hand, Filter::Any)],
    ))
    .target(&TargetSpec::one(
        TargetKind::GraveyardCard,
        Filter::Whose(&Players::You),
    ))
    .effect(&if_then(SHARES_A_TYPE, &return_to_hand(target())))])
    .card();
