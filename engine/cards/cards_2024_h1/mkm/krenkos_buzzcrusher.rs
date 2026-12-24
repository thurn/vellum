// Generated from the card store by `just card header`: notes go below the end marker.
//! Krenko's Buzzcrusher {2}{R}{R}
//! Artifact Creature — Insect Thopter, 4/4
//!
//! Flying, trample
//! When this creature enters, for each player, destroy up to one nonbasic land that player
//! controls. For each land destroyed this way, its controller may search their library for a basic
//! land card, put it onto the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrenkosBuzzcrusher
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[when_enters(&sequence(&[
        Effect::Choice(ChoiceEffect::ChooseForEachPlayer {
            players: each_player(),
            among: nonbasic_land(),
            prompt: Prompt::new(Purpose::Choose).most(1),
        }),
        destroy(those()),
        for_each_player(
            each_player(),
            &if_then(
                Condition::Compare(
                    Amount::ThoseOf(that_player()),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &may(
                    that_player(),
                    &search(
                        that_player(),
                        Filter::All(&[land(), Filter::Supertypes(Supertypes::BASIC)]),
                        Found::OntoBattlefieldTapped,
                    ),
                ),
            ),
        ),
    ]))])
    .card();
