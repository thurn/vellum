// Generated from the card store by `just card header`: notes go below the end marker.
//! Emeritus of Abundance {2}{G}
//! Creature — Elf Druid, 3/4
//!
//! Vigilance
//! This creature enters prepared.
//! Whenever this creature attacks, if you control eight or more lands, this creature becomes
//! prepared.
//!
//! Regrowth {1}{G}
//! Sorcery
//!
//! Return target card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PREPARE: Effect = Effect::SetPrepared {
    objects: this(),
    prepared: true,
};

pub static CARD: CardDef = card_with_shape(
    Card::EmeritusOfAbundanceRegrowth,
    PrintedShape::EmeritusOfAbundance,
    &[
        Printed::EmeritusOfAbundance
            .keywords(Keywords::VIGILANCE)
            .abilities(&[
                Ability::replacing(&Replacement::ENTERS_PREPARED),
                Ability::triggered(&Trigger::ATTACKS)
                    .only_if(&Condition::Compare(
                        Amount::Count(&permanents(Filter::All(&[land(), yours()]))),
                        Comparison::AtLeast,
                        Amount::Fixed(8),
                    ))
                    .effect(&PREPARE),
            ]),
        Printed::Regrowth.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Whose(&Players::You),
            ))
            .effect(&return_to_hand(target()))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Emeritus of Abundance attacking with eight lands is prepared")
            .battlefield(
                P0,
                &[
                    Card::EmeritusOfAbundanceRegrowth,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                ME.attacks_with("Emeritus of Abundance"),
                Resolve,
                ME.has(Zone::Exile, "Regrowth", 1),
            ]),
        Scenario::new("Emeritus of Abundance attacking with seven lands is not prepared")
            .battlefield(
                P0,
                &[
                    Card::EmeritusOfAbundanceRegrowth,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                ME.attacks_with("Emeritus of Abundance"),
                ME.has(Zone::Exile, "Regrowth", 0),
            ]),
    ];
}
