// Generated from the card store by `just card header`: notes go below the end marker.
//! Promise of Aclazotz {1}{B}
//! Enchantment
//!
//! At the beginning of your end step, you may sacrifice a non-Demon creature. If you do, populate.
//! (Create a token that's a copy of a creature token you control.)
//!
//! Foul Rebirth {2}{B}
//! Sorcery — Adventure
//!
//! Sacrifice a non-Demon creature. If you do, create a 4/3 white and black Vampire Demon creature
//! token with flying.
// End of the generated card header.
// Provisional (unread 85679c500fce, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Promise of Aclazotz // Foul Rebirth
static VAMPIRE_DEMON: CardDef = Token::VampireDemonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = card_with_shape(
    Card::PromiseOfAclazotz,
    PrintedShape::PromiseOfAclazotz,
    &[
        Printed::PromiseOfAclazotz.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::End,
            Players::You,
        ))
        .effect(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(
                    you(),
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Subtype(Subtype::Demon)),
                    ]),
                    1,
                ),
            ),
            if_then(Condition::Did, &populate()),
        ]))]),
        Printed::FoulRebirth.abilities(&[Ability::spell().effect(&sequence(&[
            sacrifice_chosen(
                you(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Demon)),
                ]),
                1,
            ),
            if_then(Condition::Did, &create_tokens(you(), &VAMPIRE_DEMON, 1)),
        ]))]),
    ],
)
.creating(&[&VAMPIRE_DEMON]);
