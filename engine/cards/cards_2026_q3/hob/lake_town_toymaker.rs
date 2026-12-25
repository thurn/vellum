// Generated from the card store by `just card header`: notes go below the end marker.
//! Lake-town Toymaker {3}{W}
//! Creature — Human Artificer, 3/4
//!
//! At the beginning of combat on your turn, if you've drawn two or more cards this turn, another
//! target creature you control gets +3/+0 and gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 13052854988b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LakeTownToymaker
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(3, 0),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
