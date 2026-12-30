// Generated from the card store by `just card header`: notes go below the end marker.
//! Disorder in the Court {X}{W}{U}
//! Instant
//!
//! Exile X target creatures, then investigate X times. Return the exiled cards to the battlefield
//! tapped under their owners' control at the beginning of the next end step. (To investigate,
//! create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

static CLUE: CardDef = Token::ClueToken.card();

pub static CARD: CardDef = Printed::DisorderInTheCourt
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::exactly_x(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                exile(target()),
                Effect::Keyword(&KeywordEffect::InvestigateTimes {
                    player: you(),
                    times: &Amount::X,
                    token: &CLUE,
                }),
                delay_with(1, Objects::ExiledThisWay),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &put_onto_battlefield(&PutOnto {
                tapped: true,
                ..onto_battlefield(carried_object())
            }),
        ),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&CLUE]);
