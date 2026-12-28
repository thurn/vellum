// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawn-Blessed Pennant {1}
//! Artifact
//!
//! As this artifact enters, choose Elemental, Elf, Faerie, Giant, Goblin, Kithkin, Merfolk, or
//! Treefolk.
//! Whenever a permanent you control of the chosen type enters, you gain 1 life.
//! {2}, {T}, Sacrifice this artifact: Return target card of the chosen type from your graveyard to
//! your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TYPES: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Elemental),
    Filter::Subtype(Subtype::Elf),
    Filter::Subtype(Subtype::Faerie),
    Filter::Subtype(Subtype::Giant),
    Filter::Subtype(Subtype::Goblin),
    Filter::Subtype(Subtype::Kithkin),
    Filter::Subtype(Subtype::Merfolk),
    Filter::Subtype(Subtype::Treefolk),
]);

const ONE_OF_YOURS_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Whose(&Players::You),
        Filter::Chosen(ChosenKind::CreatureType),
    ])),
);

pub static CARD: CardDef = Printed::DawnBlessedPennant
    .abilities(&[
        Ability::replacing(&Replacement::creature_type_from(&TYPES)),
        Ability::triggered(&ONE_OF_YOURS_ENTERS).effect(&gain_life(you(), 1)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Chosen(ChosenKind::CreatureType),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PENNANT: &str = Card::DawnBlessedPennant;

    pub const SCENARIOS: &[Scenario] = &[
        // Tarfire is a kindred instant, so it is a Goblin card though it is no creature card.
        Scenario::new("Dawn-Blessed Pennant counts Goblins entering and returns a Goblin card")
            .interaction(&[Card::RagingGoblin, Card::Tarfire])
            .battlefield(P0, &[Card::Mountain; 4])
            .hand(P0, &[PENNANT, Card::RagingGoblin, Card::Ornithopter])
            .graveyard(P0, &[Card::Tarfire, Prop::Vanilla])
            .actions(&[
                ME.casts(PENNANT),
                Resolve,
                ME.chooses_named("Goblin"),
                ME.casts(Card::Ornithopter),
                Resolve,
                ME.life(20),
                ME.casts(Card::RagingGoblin),
                Resolve,
                Resolve,
                ME.life(21),
                ME.activates(PENNANT, 2),
                ME.has(Zone::Graveyard, PENNANT, 1),
                Resolve,
                ME.has(Zone::Hand, Card::Tarfire, 1),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
    ];
}
