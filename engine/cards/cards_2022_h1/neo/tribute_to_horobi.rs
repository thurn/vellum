// Generated from the card store by `just card header`: notes go below the end marker.
//! Tribute to Horobi {1}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I, II — Each opponent creates a 1/1 black Rat Rogue creature token.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! Echo of Death's Wail
//! Enchantment Creature — Spirit, 3/3
//!
//! Flying, haste
//! When this creature enters, gain control of all Rat tokens.
//! Whenever this creature attacks, you may sacrifice another creature. If you do, draw a card.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Tribute to Horobi
static RAT: CardDef = Token::RatRogueToken.card();
static MAKE_RATS: Effect = create_tokens(each_opponent(), &RAT, 1);

pub static CARD: CardDef = card_with_shape(
    Card::TributeToHorobi,
    PrintedShape::TributeToHorobi,
    &[
        Printed::TributeToHorobi.abilities(&[
            Ability::chapters::<1, 2>().effect(&MAKE_RATS),
            Ability::chapter(3).effect(&sequence(&[
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
        ]),
        Printed::EchoOfDeathsWail
            .keywords(Keywords::FLYING.union(Keywords::HASTE))
            .abilities(&[
                when_enters(&modify(
                    permanents(Filter::All(&[Filter::Token, Filter::Subtype(Subtype::Rat)])),
                    &[Modification::Control],
                    Duration::Indefinite,
                )),
                whenever_attacks(&sequence(&[
                    may(
                        you(),
                        &sacrifice_another(you(), Filter::Types(Types::CREATURE)),
                    ),
                    if_then(Condition::Did, &draw(you(), 1)),
                ])),
            ]),
    ],
)
.creating(&[&RAT]);
