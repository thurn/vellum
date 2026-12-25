// Generated from the card store by `just card header`: notes go below the end marker.
//! Goldspan Dragon {3}{R}{R}
//! Creature — Dragon, 4/4
//!
//! Flying, haste
//! Whenever this creature attacks or becomes the target of a spell, create a Treasure token.
//! Treasures you control have "{T}, Sacrifice this artifact: Add two mana of any one color."
// End of the generated card header.
// Provisional (unread 42a83abb8911, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
static JOINED_EFFECT_0: Effect = create_tokens(you(), &TREASURE, 1);

pub static CARD: CardDef = Printed::GoldspanDragon
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        whenever_attacks(&JOINED_EFFECT_0),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BecomesTargetOfSpell,
                    vellum_card::Subject::This,
                )
            },
        )
        .effect(&JOINED_EFFECT_0)
        .in_paragraph_before(),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Treasure),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::mana(tap_and_sacrifice(), ManaSet::any_color(2))])
    .card()
    .creating(&[&TREASURE]);
