// Generated from the card store by `just card header`: notes go below the end marker.
//! Zhur-Taa Druid {R}{G}
//! Creature — Human Druid, 1/1
//!
//! {T}: Add {G}.
//! Whenever you tap this creature for mana, it deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (unread 34b23c4770f3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZhurTaaDruid
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::triggered(&Trigger::tapped_for_mana(
            vellum_card::Subject::This,
            Players::You,
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
