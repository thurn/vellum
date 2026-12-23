// Generated from the card store by `just card header`: notes go below the end marker.
//! Earth Rumble Wrestlers {3}{R/G}
//! Creature — Human Warrior Performer, 3/4
//!
//! Reach
//! This creature gets +1/+0 and has trample as long as you control a land creature or a land
//! entered the battlefield under your control this turn.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarthRumbleWrestlers
    .keywords(Keywords::REACH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Any(&[
            exists(&permanents(Filter::All(&[creature(), land(), yours()]))),
            Condition::Compare(
                Amount::Tally(Players::You, Tally::LandsEntered, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
        ])),
        modifications: &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
    })])
    .card();
