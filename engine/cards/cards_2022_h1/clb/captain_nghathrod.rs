// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain N'ghathrod {3}{U}{B}
//! Legendary Creature — Horror Pirate, 3/6
//!
//! Horrors you control have menace.
//! Whenever a Horror you control deals combat damage to a player, that player mills that many
//! cards.
//! At the beginning of your end step, choose target artifact or creature card in an opponent's
//! graveyard that was put there from their library this turn. Put it onto the battlefield under
//! your control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

const YOUR_HORRORS: Filter = Filter::All(&[Filter::Subtype(Subtype::Horror), yours()]);

/// "Artifact or creature card in an opponent's graveyard that was put there from their library
/// this turn", by milling or by any other instruction.
const FROM_THEIR_LIBRARY: Filter = Filter::All(&[
    Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
    Filter::Owned(&Players::EachOpponent),
    Filter::PutIntoGraveyardThisTurn {
        from: Some(Zone::Library),
    },
]);

pub static CARD: CardDef = Printed::CaptainNghathrod
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(YOUR_HORRORS),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(YOUR_HORRORS),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&Effect::Mill {
            player: that_player(),
            count: Amount::Carried,
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                FROM_THEIR_LIBRARY,
            ))
            .effect(&put_onto_battlefield(&onto_battlefield_under(
                target(),
                you(),
            ))),
    ])
    .card();
