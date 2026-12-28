// Generated from the card store by `just card header`: notes go below the end marker.
//! Rude Awakening {4}{G}
//! Sorcery
//!
//! Choose one —
//! • Untap all lands you control.
//! • Until end of turn, lands you control become 2/2 creatures that are still lands.
//! Entwine {2}{G} (Choose both if you pay the entwine cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LANDS: Objects = permanents(Filter::All(&[land(), yours()]));

pub static CARD: CardDef = Printed::RudeAwakening
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&Effect::Untap(LANDS), &[]),
        Mode::new(
            &modify(
                LANDS,
                &[
                    Modification::AddTypes(Types::CREATURE),
                    Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
                ],
                Duration::EndOfTurn,
            ),
            &[],
        ),
    ]))])
    .casting(&[CastingOption::Entwine {
        cost: mana("{2}{G}"),
        parts: &[],
    }])
    .card();
