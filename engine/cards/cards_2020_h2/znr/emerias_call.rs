// Generated from the card store by `just card header`: notes go below the end marker.
//! Emeria's Call {4}{W}{W}{W}
//! Sorcery
//!
//! Create two 4/4 white Angel Warrior creature tokens with flying. Non-Angel creatures you control
//! gain indestructible until your next turn.
//!
//! Emeria, Shattered Skyclave
//! Land
//!
//! As this land enters, you may pay 3 life. If you don't, it enters tapped.
//! {T}: Add {W}.
// End of the generated card header.
// Provisional (unread 67bcfb8ddb89, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Emeria's Call // Emeria, Shattered Skyclave
static ANGEL_WARRIOR: CardDef = Token::AngelWarriorToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = card_with_shape(
    Card::EmeriasCall,
    PrintedShape::EmeriasCall,
    &[
        Printed::EmeriasCall.abilities(&[Ability::spell().effect(&sequence(&[
            create_tokens(you(), &ANGEL_WARRIOR, 2),
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Angel)),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::UntilYourNextTurn,
            ),
        ]))]),
        Printed::EmeriaShatteredSkyclave.abilities(&[
            Ability::replacing(&Replacement::enters_tapped_unless_pay_life(3)),
            Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        ]),
    ],
)
.creating(&[&ANGEL_WARRIOR]);
