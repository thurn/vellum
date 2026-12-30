// Generated from the card store by `just card header`: notes go below the end marker.
//! Path of the Schemer {4}{B}
//! Sorcery
//!
//! Each player mills two cards. Then you put a creature card from a graveyard onto the battlefield
//! under your control. It's an artifact in addition to its other types.
//! Will of the Planeswalkers — Starting with you, each player votes for planeswalk or chaos. If
//! planeswalk gets more votes, planeswalk. If chaos gets more votes or the vote is tied, chaos
//! ensues.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::PutOnto;

/// "Planeswalk" moves no card: no format has a planar deck.
const WILL: Effect = Effect::vote(
    &["planeswalk", "chaos"],
    &if_else(
        Condition::Compare(Amount::Votes(0), Comparison::MoreThan, Amount::Votes(1)),
        &Effect::Keyword(&KeywordEffect::MayPlaneswalk(Players::You)),
        &Effect::Keyword(&KeywordEffect::ChaosEnsues),
    ),
);

pub static CARD: CardDef = Printed::PathOfTheSchemer
    .abilities(&[Ability::spell().effect(&sequence(&[
        mill(each_player(), 2),
        choose(
            you(),
            cards_in(
                Zone::Graveyard,
                &Players::EachPlayer,
                Filter::Types(Types::CREATURE),
            ),
            Prompt::new(Purpose::Choose).most(1),
        ),
        put_onto_battlefield(&PutOnto {
            changed: &[Modification::AddTypes(Types::ARTIFACT)],
            ..onto_battlefield_under(those(), you())
        }),
        WILL,
    ]))])
    .flavor_words(&[FlavorWord::last(0, "Will of the Planeswalkers")])
    .card();
