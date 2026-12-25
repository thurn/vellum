// Generated from the card store by `just card header`: notes go below the end marker.
//! Verdant Embrace {3}{G}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +3/+3 and has "At the beginning of each upkeep, create a 1/1 green
//! Saproling creature token."
// End of the generated card header.
// Provisional (unread 571599f577a9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Verdant Embrace
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::VerdantEmbrace
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3), Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&create_tokens(you(), &SAPROLING, 1)),
    ])
    .card()
    .creating(&[&SAPROLING]);
