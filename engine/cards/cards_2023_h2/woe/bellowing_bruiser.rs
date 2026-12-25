// Generated from the card store by `just card header`: notes go below the end marker.
//! Bellowing Bruiser {4}{R}
//! Creature — Ogre, 4/4
//!
//! Haste
//!
//! Beat a Path {2}{R}
//! Sorcery — Adventure
//!
//! Up to two target creatures can't block this turn. (Then exile this card. You may cast the
//! creature later from exile.)
// End of the generated card header.
// Provisional (unread 7f0cd7526283, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BellowingBruiser,
    PrintedShape::BellowingBruiser,
    &[
        Printed::BellowingBruiser.keywords(Keywords::HASTE),
        Printed::BeatAPath.abilities(&[Ability::spell()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ))]),
    ],
);
