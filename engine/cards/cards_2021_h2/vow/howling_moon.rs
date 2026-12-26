// Generated from the card store by `just card header`: notes go below the end marker.
//! Howling Moon {2}{G}
//! Enchantment
//!
//! At the beginning of combat on your turn, target Wolf or Werewolf you control gets +2/+2 until
//! end of turn.
//! Whenever an opponent casts their second spell each turn, create a 2/2 green Wolf creature token.
// End of the generated card header.
// Provisional (unread 3e8aeb0ba224, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Howling Moon
static WOLF: CardDef = Token::WolfTokenG.card();

pub static CARD: CardDef = Printed::HowlingMoon
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Subtype(Subtype::Wolf), Filter::Whose(&Players::You)]),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Werewolf),
                        Filter::Whose(&Players::You),
                    ]),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
        Ability::triggered(
            &Trigger::casts(Players::EachOpponent, Filter::Any).numbered(CastNumber::ByCaster(2)),
        )
        .effect(&create_tokens(you(), &WOLF, 1)),
    ])
    .card()
    .creating(&[&WOLF]);
