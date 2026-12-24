// Generated from the card store by `just card header`: notes go below the end marker.
//! Baxter Stockman {3}{U}{R}
//! Legendary Creature — Human Scientist, 3/3
//!
//! When Baxter Stockman enters, create a 1/1 colorless Robot artifact creature token.
//! At the beginning of combat on your turn, target artifact creature you control gets +3/+0 and
//! gains first strike and vigilance until end of turn.
// End of the generated card header.
// Provisional (unread 766d79bfd005, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Baxter Stockman
static ROBOT: CardDef = Token::RobotToken.card();

pub static CARD: CardDef = Printed::BaxterStockman
    .abilities(&[
        when_enters(&create_tokens(you(), &ROBOT, 1)),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(3, 0),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE.union(Keywords::VIGILANCE)),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&ROBOT]);
