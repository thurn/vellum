// Generated from the card store by `just card header`: notes go below the end marker.
//! Cabaretti Charm {R}{G}{W}
//! Instant
//!
//! Choose one —
//! • Cabaretti Charm deals damage equal to the number of creatures you control to target creature
//! or planeswalker.
//! • Creatures you control get +1/+1 and gain trample until end of turn.
//! • Create two 1/1 green and white Citizen creature tokens.
// End of the generated card header.
// Phase draft 8b82a5fed75e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Cabaretti Charm
static CITIZEN: CardDef = Token::CitizenToken.card();

pub static CARD: CardDef = Printed::CabarettiCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
            },
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            )],
        ),
        Mode::new(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            ),
            &[],
        ),
        Mode::new(&create_tokens(you(), &CITIZEN, 2), &[]),
    ]))])
    .card()
    .creating(&[&CITIZEN]);
