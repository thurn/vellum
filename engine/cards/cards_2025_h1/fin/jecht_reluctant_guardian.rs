// Generated from the card store by `just card header`: notes go below the end marker.
//! Jecht, Reluctant Guardian {3}{B}
//! Legendary Creature — Human Warrior, 4/3
//!
//! Menace
//! Whenever Jecht deals combat damage to a player, you may exile it, then return it to the
//! battlefield transformed under its owner's control.
//!
//! Braska's Final Aeon
//! Legendary Enchantment Creature — Saga Nightmare, 7/7
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — Jecht Beam — Each opponent discards a card and you draw a card.
//! III — Ultimate Jecht Shot — Each opponent sacrifices two creatures of their choice.
//! Menace
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::JechtReluctantGuardian,
    PrintedShape::JechtReluctantGuardian,
    &[
        Printed::JechtReluctantGuardian
            .keywords(Keywords::MENACE)
            .abilities(&[
                Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&may(
                    you(),
                    &sequence(&[exile(this()), return_transformed(those())]),
                )),
            ]),
        Printed::BraskasFinalAeon
            .keywords(Keywords::MENACE)
            .abilities(&[
                Ability::chapters::<1, 2>()
                    .effect(&sequence(&[discard(each_opponent(), 1), draw(you(), 1)])),
                Ability::chapter(3).effect(&sacrifice_chosen(each_opponent(), creature(), 2)),
            ])
            .flavor_words(&[
                FlavorWord::new(0, "Jecht Beam"),
                FlavorWord::new(1, "Ultimate Jecht Shot"),
            ]),
    ],
);
