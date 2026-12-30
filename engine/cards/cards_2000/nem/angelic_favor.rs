// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Favor {3}{W}
//! Instant
//!
//! If you control a Plains, you may tap an untapped creature you control rather than pay this
//! spell's mana cost.
//! Cast this spell only during combat.
//! Create a 4/4 white Angel creature token with flying. Exile it at the beginning of the next end
//! step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ANGEL: CardDef = Token::AngelToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::AngelicFavor
    .cast_only_if(&Condition::During {
        turn: None,
        point: TurnPoint::Phase(TurnPhase::Combat),
    })
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            create_tokens(you(), &ANGEL, 1),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .casting(&[CastingOption::alternative_if(
        &exists(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Plains),
        ]))),
        ManaCost::NONE,
        &[CostPart::tap_n(creature(), 1)],
    )])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&ANGEL]);
