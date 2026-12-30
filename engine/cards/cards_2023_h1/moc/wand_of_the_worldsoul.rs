// Generated from the card store by `just card header`: notes go below the end marker.
//! Wand of the Worldsoul {2}{W}
//! Artifact
//!
//! This artifact enters tapped.
//! {T}: Add {W}.
//! {T}: The next spell you cast this turn has convoke.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WandOfTheWorldsoul
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::activated(Cost::of_parts(&[CostPart::TAP])).effect(&Effect::Keyword(
            &KeywordEffect::NextSpell(NextSpellEffect::NextSpellHas(you(), Keywords::CONVOKE)),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WAND: &str = Card::WandOfTheWorldsoul;
    const BEAR: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        // With no land, the two untapped creatures pay for the third.
        Scenario::new("Creatures convoke the spell cast after the Wand's ability")
            .battlefield(P0, &[WAND, BEAR, BEAR])
            .hand(P0, &[BEAR])
            .actions(&[
                ME.activates(WAND, 2),
                Resolve,
                ME.casts(BEAR),
                ME.tapped(BEAR, 2),
                Resolve,
                ME.controls(BEAR, 3),
            ]),
    ];
}
