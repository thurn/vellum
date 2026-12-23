// Generated from the card store by `just card header`: notes go below the end marker.
//! Silk, Web Weaver {2}{G}{W}
//! Legendary Creature — Spider Human Hero, 3/5
//!
//! Web-slinging {1}{G}{W} (You may cast this spell for {1}{G}{W} if you also return a tapped
//! creature you control to its owner's hand.)
//! Whenever you cast a creature spell, create a 1/1 green and white Human Citizen creature token.
//! {3}{G}{W}: Creatures you control get +2/+2 and gain vigilance until end of turn.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Silk, Web Weaver
static HUMAN_CITIZEN: CardDef = Token::HumanCitizenToken.card();

pub static CARD: CardDef = Printed::SilkWebWeaver
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&create_tokens(you(), &HUMAN_CITIZEN, 1)),
        Ability::activated(Cost::mana(mana("{3}{G}{W}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .casting(&[CastingOption::keyed(
        CostKeyword::WebSlinging,
        mana("{1}{G}{W}"),
    )])
    .card()
    .creating(&[&HUMAN_CITIZEN]);
