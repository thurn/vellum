// Generated from the card store by `just card header`: notes go below the end marker.
//! Imoti, Celebrant of Bounty {3}{G}{U}
//! Legendary Creature — Snake Druid, 3/1
//!
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
//! Spells you cast with mana value 6 or greater have cascade.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Spells you cast with mana value 6 or greater".
const YOUR_BIG_SPELLS: Filter = Filter::All(&[
    Filter::stat(Stat::ManaValue, Comparison::AtLeast, StatValue::Number(6)),
    yours(),
    Filter::InZone(Zone::Stack),
]);

pub static CARD: CardDef = Printed::ImotiCelebrantOfBounty
    .abilities(&[
        Ability::cascade(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(YOUR_BIG_SPELLS),
            condition: None,
            modifications: &[Modification::grant_to_cards(0)],
        }),
    ])
    .grants(&[Ability::cascade()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const IMOTI: &str = Card::ImotiCelebrantOfBounty;
    const WURM: &str = Card::CrawWurm;
    const FOREST: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] = &[
        // Craw Wurm has mana value 6, so it has cascade.
        Scenario::new("A spell of mana value 6 has cascade")
            .interaction(&[WURM])
            .hand(P0, &[WURM])
            .battlefield(P0, &[IMOTI, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST])
            .library(P0, &[Prop::Vanilla])
            .actions(&[
                ME.casts(WURM),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Prop::Vanilla),
                Resolve,
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.controls(WURM, 1),
            ]),
    ];
}
