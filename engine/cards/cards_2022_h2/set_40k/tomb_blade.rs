// Generated from the card store by `just card header`: notes go below the end marker.
//! Tomb Blade {4}{B}{B}
//! Artifact Creature — Necron, 5/4
//!
//! Flying
//! Whenever this creature deals combat damage to a player, that player loses life equal to the
//! number of creatures they control unless they sacrifice a creature of their choice.
//! Unearth {6}{B}{B}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TombBlade
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .recipient_first()
            .effect(&unless(
                &Effect::LoseLife {
                    player: that_player(),
                    amount: Amount::Count(&permanents_controlled_by(
                        &Players::ThatPlayer,
                        Filter::Types(Types::CREATURE),
                    )),
                },
                that_player(),
                Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::CREATURE))]),
            )),
        Ability::unearth(mana("{6}{B}{B}"), 2),
        Ability::unearth_exile(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
