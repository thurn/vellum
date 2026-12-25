// Generated from the card store by `just card header`: notes go below the end marker.
//! Loyal Apprentice {1}{R}
//! Creature — Human Artificer, 2/1
//!
//! Haste
//! Lieutenant — At the beginning of combat on your turn, if you control your commander, create a
//! 1/1 colorless Thopter artifact creature token with flying. That token gains haste until end of
//! turn.
// End of the generated card header.
// Provisional (unread 12eebe3161b8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Loyal Apprentice
static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::LoyalApprentice
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Commander,
                        Filter::Owned(&Players::You),
                        Filter::Whose(&Players::You),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .lieutenant()
            .effect(&sequence(&[
                create_tokens(you(), &THOPTER, 1),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Token))])])
    .card()
    .creating(&[&THOPTER]);
