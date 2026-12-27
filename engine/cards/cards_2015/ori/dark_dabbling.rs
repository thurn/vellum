// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Dabbling {2}{B}
//! Instant
//!
//! Regenerate target creature. Draw a card. (The next time the creature would be destroyed this
//! turn, instead tap it, remove it from combat, and heal all damage on it.)
//! Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, also
//! regenerate each other creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURES: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::DarkDabbling
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            regenerate(target()),
            draw(you(), 1),
            if_then(
                spell_mastery(),
                &regenerate(Objects::ExceptThose(&YOUR_CREATURES)),
            ),
        ]))])
    .flavor_words(&[FlavorWord::last(0, "Spell mastery")])
    .card();
