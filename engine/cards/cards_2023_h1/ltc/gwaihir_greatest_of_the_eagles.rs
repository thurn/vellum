// Generated from the card store by `just card header`: notes go below the end marker.
//! Gwaihir, Greatest of the Eagles {4}{W}
//! Legendary Creature — Bird Noble, 5/5
//!
//! Flying
//! Whenever Gwaihir attacks, target attacking creature gains flying until end of turn.
//! At the beginning of each end step, if you gained 3 or more life this turn, create a 3/3 white
//! Bird creature token with flying and "Whenever this token attacks, target attacking creature
//! gains flying until end of turn."
// End of the generated card header.
// Provisional (unread 5f014ee8dd1c, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Gwaihir, Greatest of the Eagles
static BIRD: CardDef = Token::BirdTokenW
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();

pub static CARD: CardDef = Printed::GwaihirGreatestOfTheEagles
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&create_tokens(you(), &BIRD, 1)),
    ])
    .card()
    .creating(&[&BIRD]);
