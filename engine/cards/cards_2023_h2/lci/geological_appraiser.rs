// Generated from the card store by `just card header`: notes go below the end marker.
//! Geological Appraiser {2}{R}{R}
//! Creature — Human Artificer, 3/2
//!
//! When this creature enters, if you cast it, discover 3. (Exile cards from the top of your library
//! until you exile a nonland card with mana value 3 or less. Cast it without paying its mana cost
//! or put it into your hand. Put the rest on the bottom in a random order.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const DISCOVER: Effect = discover!(Amount::Fixed(3));

pub static CARD: CardDef = Printed::GeologicalAppraiser
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Cast(Objects::This))
        .effect(&DISCOVER)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const APPRAISER: &str = Card::GeologicalAppraiser;
    const BOLT: &str = Card::LightningBolt;
    const DELVER: &str = Card::DelverOfSecrets;
    const THRILL: &str = Card::ThrillOfPossibility;

    const fn discover(name: &'static str, library: &'static [&'static str]) -> Scenario {
        Scenario::new(name)
            .at(4, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Mountain; 4])
            .hand(P0, &[APPRAISER])
            .library(P0, library)
    }

    pub const SCENARIOS: &[Scenario] = &[
        discover(
            "Geological Appraiser discovers a spell with a target",
            &[Card::Island, BOLT, Card::Forest],
        )
        .interaction(&[BOLT])
        .actions(&[
            ME.casts(APPRAISER),
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            THEM.life(17),
            ME.library_top(&[Card::Forest, Card::Island]),
        ]),
        discover(
            "Geological Appraiser puts a double-faced card in hand",
            &[DELVER],
        )
        .interaction(&[DELVER])
        .actions(&[
            ME.casts(APPRAISER),
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            ME.has(Zone::Hand, DELVER, 1),
        ]),
        discover(
            "Geological Appraiser cannot pay the discard cost",
            &[THRILL],
        )
        .interaction(&[THRILL])
        .actions(&[ME.casts(APPRAISER), ME.has(Zone::Hand, THRILL, 1)]),
        discover("Geological Appraiser discovers with an empty library", &[])
            .actions(&[ME.casts(APPRAISER), ME.controls(APPRAISER, 1)]),
    ];
}
