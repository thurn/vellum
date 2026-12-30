// Generated from the card store by `just card header`: notes go below the end marker.
//! Disciple of Caelus Nin {4}{W}
//! Creature — Human Wizard, 3/4
//!
//! When this creature enters, starting with you, each player chooses up to five permanents they
//! control. All permanents other than this creature that weren't chosen this way phase out.
//! Permanents can't phase in.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiscipleOfCaelusNin
    .abilities(&[
        when_enters(&phase_out_unchosen(5, this())),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CantPhaseIn(permanents(Filter::Any)),
            when: When::Never,
        }),
    ])
    .card();
