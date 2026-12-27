// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Dabbling {2}{B}
//! Instant
//!
//! Regenerate target creature. Draw a card. (The next time the creature would be destroyed this
//! turn, instead tap it, remove it from combat, and heal all damage on it.)
//! Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, also
//! regenerate each other creature you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OTHER_CREATURES: Objects = permanents(Filter::All(&[
    creature_you_control(),
    Filter::Not(&Filter::OneOf(&target())),
]));

pub static CARD: CardDef = Printed::DarkDabbling
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            regenerate(target()),
            draw(you(), 1),
            if_then(spell_mastery(), &regenerate(OTHER_CREATURES)),
        ]))])
    .flavor_words(&[FlavorWord::last(0, "Spell mastery")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("Spell mastery shields each creature once")
        .interaction(&[Card::Pyroclasm])
        .graveyard(P0, &[Prop::Instant, Prop::Sorcery])
        .battlefield(
            P0,
            &[
                Prop::GreenCreature,
                Prop::Vanilla,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
            ],
        )
        .hand(P0, &[Card::DarkDabbling, Card::Pyroclasm, Card::Pyroclasm])
        .library(P0, &[Card::Island])
        .actions(&[
            ME.casts(Card::DarkDabbling),
            ME.targets(Prop::GreenCreature),
            Resolve,
            ME.has(Zone::Hand, Card::Island, 1),
            ME.casts(Card::Pyroclasm),
            Resolve,
            ME.tapped(Prop::GreenCreature, 1),
            ME.tapped(Prop::Vanilla, 1),
            ME.casts(Card::Pyroclasm),
            Resolve,
            ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
            ME.has(Zone::Graveyard, Prop::Vanilla, 1),
        ])];
}
