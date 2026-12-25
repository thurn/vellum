// Generated from the card store by `just card header`: notes go below the end marker.
//! Belligerent of the Ball {2}{R}
//! Creature — Ogre Warrior, 3/3
//!
//! Celebration — At the beginning of combat on your turn, if two or more nonland permanents entered
//! the battlefield under your control this turn, target creature you control gets +1/+0 and gains
//! menace until end of turn. (It can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (unread 958f2ebb814c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BelligerentOfTheBall
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::You,
                    Tally::EnteredMatching(&Filter::Not(&Filter::Types(Types::LAND))),
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::MENACE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Celebration")])
    .card();
