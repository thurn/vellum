// Generated from the card store by `just card header`: notes go below the end marker.
//! Rammas Echor, Ancient Shield {3}{W}
//! Legendary Artifact
//!
//! Whenever you cast your second spell each turn, draw a card, then create a 0/3 white Wall
//! creature token with defender.
//! At the beginning of combat on your turn, creatures you control with defender gain exalted until
//! end of turn. (Whenever a creature you control attacks alone, it gets +1/+1 until end of turn for
//! each instance of exalted among permanents you control.)
// End of the generated card header.
// Provisional (unread 9d1602e5ceb5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rammas Echor, Ancient Shield
static WALL: CardDef = Token::WallToken.keywords(Keywords::DEFENDER).card();

pub static CARD: CardDef = Printed::RammasEchorAncientShield
    .abilities(&[
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
        )
        .effect(&sequence(&[draw(you(), 1), create_tokens(you(), &WALL, 1)])),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Keywords(Keywords::DEFENDER),
                ])),
                &[Modification::grant(0)],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .grants(&[Ability::exalted()])
    .card()
    .creating(&[&WALL]);
