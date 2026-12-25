// Generated from the card store by `just card header`: notes go below the end marker.
//! Abyssal Harvester {1}{B}{B}
//! Creature — Demon Warlock, 3/2
//!
//! {T}: Exile target creature card from a graveyard that was put there this turn. Create a token
//! that's a copy of it, except it's a Nightmare in addition to its other types. Then exile all
//! other Nightmare tokens you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creature card ... that was put there this turn", from any zone.
static FRESH: Filter = Filter::All(&[creature(), Filter::PutIntoGraveyardThisTurn { from: None }]);

pub static CARD: CardDef = Printed::AbyssalHarvester
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::graveyard_card(FRESH))
        .effect(&sequence(&[
            exile(target()),
            create_copy_except(you(), those(), ExceptIx::new(0)),
            // "Those" are the tokens just created now.
            exile(Objects::ExceptThose(&permanents(Filter::All(&[
                Filter::Token,
                Filter::Subtype(Subtype::Nightmare),
                yours(),
            ])))),
        ]))])
    .excepts(&[CopyException(&[CopyChange::AddSubtype(Subtype::Nightmare)])])
    .card();
