// Generated from the card store by `just card header`: notes go below the end marker.
//! Righteous Authority {3}{W}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 for each card in its controller's hand.
//! At the beginning of the draw step of enchanted creature's controller, that player draws an
//! additional card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RighteousAuthority
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &Amount::Count(&cards_in(
                    Zone::Hand,
                    &controller_of(Objects::AttachedTo),
                    Filter::Any,
                )),
                &Amount::Count(&cards_in(
                    Zone::Hand,
                    &controller_of(Objects::AttachedTo),
                    Filter::Any,
                )),
            )],
        }),
        Ability::triggered(&Trigger::step(
            TurnStep::Draw,
            controller_of(Objects::AttachedTo),
        ))
        .effect(&draw(that_player(), 1)),
    ])
    .card();
