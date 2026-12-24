// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Mercadia {1}{R}
//! Battle — Siege, defense 4
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, you may discard a card. If you do, draw two cards.
//!
//! Kyren Flamewright
//! Creature — Goblin Spellshaper, 3/3
//!
//! {2}{R}, {T}, Discard a card: Create two 1/1 blue and red Elemental creature tokens. Creatures
//! you control get +1/+0 and gain haste until end of turn.
// End of the generated card header.
// Provisional (unread cb420730b061, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Invasion of Mercadia // Kyren Flamewright
static ELEMENTAL: CardDef = Token::ElementalTokenUr.card();

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfMercadia,
    PrintedShape::InvasionOfMercadia,
    &[
        Printed::InvasionOfMercadia.abilities(&[
            Ability::siege(),
            when_enters(&sequence(&[
                may(you(), &discard(you(), 1)),
                if_then(Condition::Did, &draw(you(), 2)),
            ])),
        ]),
        Printed::KyrenFlamewright.abilities(&[Ability::activated(Cost::of(
            mana("{2}{R}"),
            &[CostPart::TAP, CostPart::discard(Filter::Any)],
        ))
        .effect(&sequence(&[
            create_tokens(you(), &ELEMENTAL, 2),
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::HASTE),
                ],
                Duration::EndOfTurn,
            ),
        ]))]),
    ],
)
.creating(&[&ELEMENTAL]);
