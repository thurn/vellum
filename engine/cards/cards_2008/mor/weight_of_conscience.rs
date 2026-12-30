// Generated from the card store by `just card header`: notes go below the end marker.
//! Weight of Conscience {1}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't attack.
//! Tap two untapped creatures you control that share a creature type: Exile enchanted creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeightOfConscience
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::activated(Cost::of_parts(&[CostPart::tap_sharing_creature_type(
            creature_you_control(),
            2,
        )]))
        .effect(&exile(Objects::AttachedTo)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The Elk shares no creature type with an Elf, so only the three Elves may be tapped.
        Scenario::new("Weight of Conscience exiles the creature for two of three Elves")
            .interaction(&[
                Card::LlanowarElves,
                Card::ElvishMystic,
                Card::FyndhornElves,
                Card::GoblinGuide,
            ])
            .hand(P0, &[Card::WeightOfConscience])
            .battlefield(P0, &[Card::Plains, Card::Plains, Card::WetlandSambar])
            // Summoning-sick Elves can't pay for the Aura, but its ability can still tap them.
            .permanents(
                P0,
                &[
                    Permanent::new(Card::LlanowarElves).sick(),
                    Permanent::new(Card::ElvishMystic).sick(),
                    Permanent::new(Card::FyndhornElves).sick(),
                ],
            )
            .battlefield(P1, &[Card::GoblinGuide])
            .actions(&[
                ME.casts(Card::WeightOfConscience),
                ME.targets(Card::GoblinGuide),
                Resolve,
                ME.activates(Card::WeightOfConscience, 2),
                ME.picks(Card::LlanowarElves),
                ME.picks(Card::FyndhornElves),
                ME.tapped(Card::LlanowarElves, 1),
                ME.tapped(Card::FyndhornElves, 1),
                ME.tapped(Card::ElvishMystic, 0),
                Resolve,
                THEM.has(Zone::Exile, Card::GoblinGuide, 1),
                ME.has(Zone::Graveyard, Card::WeightOfConscience, 1),
            ]),
    ];
}
