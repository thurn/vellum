// Generated from the card store by `just card header`: notes go below the end marker.
//! Derelict Attic {2}{B}
//! Enchantment — Room
//!
//! When you unlock this door, you draw two cards and you lose 2 life.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Widow's Walk {3}{B}
//! Enchantment — Room
//!
//! Whenever a creature you control attacks alone, it gets +1/+0 and gains deathtouch until end of
//! turn.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = room(&doors(
    Card::DerelictAtticWidowsWalk,
    &halves(
        Printed::DerelictAttic.abilities(&[when_unlocked(&sequence(&[
            draw(you(), 2),
            lose_life(you(), 2),
        ]))]),
        Printed::WidowsWalk.abilities(&[Ability::triggered(&Trigger::attacks_alone(
            vellum_card::Subject::A(Filter::All(&[creature(), yours()])),
            Players::You,
        ))
        .effect(&modify(
            that_card(),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
            ],
            Duration::EndOfTurn,
        ))]),
    ),
));
