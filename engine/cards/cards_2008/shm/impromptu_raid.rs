// Generated from the card store by `just card header`: notes go below the end marker.
//! Impromptu Raid {3}{R/G}
//! Enchantment
//!
//! {2}{R/G}: Reveal the top card of your library. If it isn't a creature card, put it into your
//! graveyard. Otherwise, put that card onto the battlefield. That creature gains haste. Sacrifice
//! it at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImpromptuRaid
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{R/G}"))).effect(&sequence(&[
            reveal(top_of_library(&Players::You, 1)),
            if_else(
                Condition::Not(&Condition::CardIs(those(), creature())),
                &put_into_graveyard(those()),
                &sequence(&[
                    put_onto_battlefield(&const { onto_battlefield(those()) }),
                    modify(
                        those(),
                        &[Modification::AddKeywords(Keywords::HASTE)],
                        Duration::Indefinite,
                    ),
                    delay_with(1, those()),
                ]),
            ),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .card();
