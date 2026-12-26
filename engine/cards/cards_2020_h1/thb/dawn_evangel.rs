// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawn Evangel {2}{W}
//! Enchantment Creature — Human Cleric, 2/3
//!
//! Whenever a creature dies, if an Aura you controlled was attached to it, return target creature
//! card with mana value 2 or less from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DawnEvangel
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::A(creature()),
            )
        },
    )
    .only_if(&Condition::Is(Objects::TriggeredOn, Filter::EnchantedByYou))
    .target(&TargetSpec::one(
        TargetKind::GraveyardCard,
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            mana_value_at_most(2),
        ]),
    ))
    .effect(&return_to_hand(target()))])
    .card();
