// Generated from the card store by `just card header`: notes go below the end marker.
//! Wolfwillow Haven {1}{G}
//! Enchantment — Aura
//!
//! Enchant land
//! Whenever enchanted land is tapped for mana, its controller adds an additional {G}.
//! {4}{G}, Sacrifice this Aura: Create a 2/2 green Wolf creature token. Activate only during your
//! turn.
// End of the generated card header.
// Provisional (unread a09bf759c06f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Wolfwillow Haven
static WOLF: CardDef = Token::WolfToken.card();

pub static CARD: CardDef = Printed::WolfwillowHaven
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::mana_change(&ManaChange::adds(
            Tapped::AttachedTo,
            Added::Of(ManaSet::one(ManaColor::Green)),
        )),
        Ability::activated(Cost::of(mana("{4}{G}"), &[CostPart::SACRIFICE]))
            .during_your_turn()
            .effect(&create_tokens(you(), &WOLF, 1)),
    ])
    .card()
    .creating(&[&WOLF]);
