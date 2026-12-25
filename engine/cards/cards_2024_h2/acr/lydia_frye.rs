// Generated from the card store by `just card header`: notes go below the end marker.
//! Lydia Frye {2}{U/B}
//! Legendary Creature — Human Assassin, 3/2
//!
//! Lydia Frye can't be blocked by creatures with power 3 or greater.
//! At the beginning of your end step, surveil X, where X is the number of tapped Assassins you
//! control. (Look at the top X cards of your library, then put any number of them into your
//! graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (unread 10c6f8068e08, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LydiaFrye
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_least(3)),
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .where_x()
            .effect(&Effect::Surveil {
                player: you(),
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Assassin),
                    Filter::Whose(&Players::You),
                    Filter::Tapped,
                ]))),
            }),
    ])
    .card();
