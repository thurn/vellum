// Generated from the card store by `just card header`: notes go below the end marker.
//! Garruk Wildspeaker {2}{G}{G}
//! Legendary Planeswalker — Garruk, loyalty 3
//!
//! +1: Untap two target lands.
//! −1: Create a 3/3 green Beast creature token.
//! −4: Creatures you control get +3/+3 and gain trample until end of turn.
// End of the generated card header.

use crate::prelude::*;
// Token printings as made by: Garruk Wildspeaker
static BEAST: CardDef = Token::BeastToken.card();

pub static CARD: CardDef = Printed::GarrukWildspeaker
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::exactly(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&Effect::Untap(target())),
        Ability::activated(Cost::loyalty(-1)).effect(&create_tokens(you(), &BEAST, 1)),
        Ability::activated(Cost::loyalty(-4)).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(3, 3),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&BEAST]);
