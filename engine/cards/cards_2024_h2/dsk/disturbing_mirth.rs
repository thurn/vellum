// Generated from the card store by `just card header`: notes go below the end marker.
//! Disturbing Mirth {B}{R}
//! Enchantment
//!
//! When this enchantment enters, you may sacrifice another enchantment or creature. If you do, draw
//! two cards.
//! When you sacrifice this enchantment, manifest dread. (Look at the top two cards of your library.
//! Put one onto the battlefield face down as a 2/2 creature and the other into your graveyard. Turn
//! it face up any time for its mana cost if it's a creature card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SACRIFICED: Trigger = Trigger::sacrifices(Players::You, vellum_card::Subject::This);

pub static CARD: CardDef = Printed::DisturbingMirth
    .abilities(&[
        when_enters(&sequence(&[
            may(
                you(),
                &sacrifice_another(
                    Players::You,
                    Filter::Types(Types::ENCHANTMENT.union(Types::CREATURE)),
                ),
            ),
            if_then(Condition::Did, &draw(you(), 2)),
        ])),
        Ability::triggered(&SACRIFICED).effect(&manifest_dread(you())),
    ])
    .card();
