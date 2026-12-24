// Generated from the card store by `just card header`: notes go below the end marker.
//! Painter's Studio {2}{R}
//! Enchantment — Room
//!
//! When you unlock this door, exile the top two cards of your library. You may play them until the
//! end of your next turn.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Defaced Gallery {1}{R}
//! Enchantment — Room
//!
//! Whenever you attack, attacking creatures you control get +1/+0 until end of turn.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = room(&doors(
    Card::PaintersStudioDefacedGallery,
    &halves(
        Printed::PaintersStudio.abilities(&[when_unlocked(&sequence(&[
            exile(top_of_library(&Players::You, 2)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ]))]),
        Printed::DefacedGallery.abilities(&[Ability::triggered(&Trigger::attack(Players::You))
            .effect(&modify(
                permanents(Filter::All(&[creature(), yours(), Filter::Attacking])),
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            ))]),
    ),
));
