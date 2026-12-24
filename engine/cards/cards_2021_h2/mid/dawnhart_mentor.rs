// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawnhart Mentor {2}{G}
//! Creature — Human Warlock, 0/4
//!
//! When this creature enters, create a 1/1 white Human creature token.
//! Coven — {5}{G}: Target creature you control gets +3/+3 and gains trample until end of turn.
//! Activate only if you control three or more creatures with different powers.
// End of the generated card header.
// Provisional (unread 2966e97e52e1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Dawnhart Mentor
static HUMAN: CardDef = Token::HumanTokenW.card();

pub static CARD: CardDef = Printed::DawnhartMentor
    .abilities(&[
        when_enters(&create_tokens(you(), &HUMAN, 1)),
        Ability::activated(Cost::mana(mana("{5}{G}")))
            .only_if(&Condition::Compare(
                Amount::Distinct(
                    Quality::Power,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                ),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .coven()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(3, 3),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&HUMAN]);
