// Generated from the card store by `just card header`: notes go below the end marker.
//! Metrognome {4}
//! Artifact
//!
//! When a spell or ability an opponent controls causes you to discard this card, create four 1/1
//! colorless Gnome artifact creature tokens.
//! {4}, {T}: Create a 1/1 colorless Gnome artifact creature token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Metrognome
static GNOME: CardDef = Token::GnomeToken.card();

pub static CARD: CardDef = Printed::Metrognome
    .abilities(&[
        Ability::triggered(&Trigger::DISCARDED_BY_OPPONENT)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .effect(&create_tokens(you(), &GNOME, 4)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &GNOME,
            1,
        )),
    ])
    .card()
    .creating(&[&GNOME]);
