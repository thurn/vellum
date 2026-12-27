// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiend of the Shadows {3}{B}{B}
//! Creature — Vampire Wizard, 3/3
//!
//! Flying
//! Whenever this creature deals combat damage to a player, that player exiles a card from their
//! hand. You may play that card for as long as it remains exiled.
//! Sacrifice a Human: Regenerate this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiendOfTheShadows
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            choose(
                that_player(),
                hand_of(&that_player()),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile(those()),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.played(),
            ),
        ])),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Human,
        ))]))
        .effect(&regenerate(this())),
    ])
    .card();
