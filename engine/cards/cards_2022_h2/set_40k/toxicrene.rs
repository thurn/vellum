// Generated from the card store by `just card header`: notes go below the end marker.
//! Toxicrene {3}{G}
//! Creature — Tyranid, 2/4
//!
//! Reach, deathtouch
//! Hypertoxic Miasma — All lands have "{T}: Add one mana of any color" and lose all other
//! abilities.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Toxicrene
    .keywords(Keywords::DEATHTOUCH.union(Keywords::REACH))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Types(Types::LAND)),
        condition: None,
        modifications: &[Modification::LoseAllAbilities, Modification::grant(0)],
    })])
    .wordings(&[Wording::of(0).says_losses_last()])
    .flavor_words(&[FlavorWord::new(0, "Hypertoxic Miasma")])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TOXICRENE: &str = Card::Toxicrene;
    const MAZE: &str = Card::MazeOfIth;
    const BEARS: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        // A land that prints no mana ability pays for a green spell.
        Scenario::new("Toxicrene lets a Maze of Ith tap for green")
            .interaction(&[MAZE])
            .battlefield(P0, &[TOXICRENE, MAZE, MAZE])
            .hand(P0, &[BEARS])
            .actions(&[ME.casts(BEARS), Resolve, ME.controls(BEARS, 1)]),
    ];
}
