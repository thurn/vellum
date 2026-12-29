// Generated from the card store by `just card header`: notes go below the end marker.
//! Necromantic Selection {4}{B}{B}{B}
//! Sorcery
//!
//! Destroy all creatures, then return a creature card put into a graveyard this way to the
//! battlefield under your control. It's a black Zombie in addition to its other colors and types.
//! Exile Necromantic Selection.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NecromanticSelection
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(creature())),
        choose(
            you(),
            matching(&Objects::DestroyedBySpell, creature()),
            Prompt::new(Purpose::Choose).most(1),
        ),
        put_onto_battlefield(&onto_battlefield_under(those(), you())),
        modify(
            those(),
            &[
                Modification::AddColors(Colors::BLACK),
                Modification::AddSubtypeWord(vellum_card::SubtypeWord::new(Subtype::Zombie)),
            ],
            Duration::Indefinite,
        ),
        exile(this()),
    ]))])
    .card();
