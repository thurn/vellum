// Generated from the card store by `just card header`: notes go below the end marker.
//! Noxious Gearhulk {4}{B}{B}
//! Artifact Creature — Construct, 5/4
//!
//! Menace
//! When this creature enters, you may destroy another target creature. If a creature is destroyed
//! this way, you gain life equal to its toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoxiousGearhulk
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
        .effect(&sequence(&[
            may(you(), &destroy(target())),
            if_then(
                Condition::Did,
                &Effect::GainLife {
                    player: you(),
                    amount: Amount::Toughness(target()),
                },
            ),
        ]))])
    .wordings(&[Wording::of(0).says_if_destroyed()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HULK: &str = Card::NoxiousGearhulk;
    const LANDS: &[&str] = &[
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Plains,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // Ruling 2: an indestructible creature isn't destroyed, so no life is gained.
        Scenario::new("Noxious Gearhulk gains no life from an indestructible creature")
            .interaction(&[Card::DarksteelMyr])
            .battlefield(P0, LANDS)
            .battlefield(P1, &[Card::DarksteelMyr])
            .hand(P0, &[HULK])
            .actions(&[
                ME.casts(HULK),
                Resolve,
                Resolve,
                ME.yes(),
                THEM.has(Zone::Battlefield, Card::DarksteelMyr, 1),
                ME.life(20),
            ]),
        Scenario::new("Noxious Gearhulk may leave its target alone")
            .battlefield(P0, LANDS)
            .battlefield(P1, &[Prop::GreenCreature])
            .hand(P0, &[HULK])
            .actions(&[
                ME.casts(HULK),
                Resolve,
                Resolve,
                ME.no(),
                THEM.has(Zone::Battlefield, Prop::GreenCreature, 1),
                ME.life(20),
            ]),
        // A token is destroyed like any creature.
        Scenario::new("Noxious Gearhulk gains life for destroying a token")
            .interaction(&[Card::RaiseTheAlarm])
            .battlefield(P0, LANDS)
            .hand(P0, &[Card::RaiseTheAlarm, HULK])
            .actions(&[
                ME.casts(Card::RaiseTheAlarm),
                Resolve,
                ME.casts(HULK),
                Resolve,
                Resolve,
                ME.yes(),
                ME.life(21),
            ]),
        // A crewed Vehicle is a creature, though the card that reaches the graveyard isn't.
        Scenario::new("Noxious Gearhulk gains life for destroying a crewed Vehicle")
            .interaction(&[Card::SmugglersCopter])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::SmugglersCopter,
                    Prop::GreenCreature,
                ],
            )
            .hand(P0, &[HULK])
            .actions(&[
                ME.activates(Card::SmugglersCopter, 2),
                Resolve,
                ME.casts(HULK),
                Resolve,
                ME.targets(Card::SmugglersCopter),
                Resolve,
                ME.yes(),
                ME.has(Zone::Graveyard, Card::SmugglersCopter, 1),
                ME.life(23),
            ]),
        // Ruling 2: a creature destroyed into exile was still destroyed. Ruling 1: its
        // toughness is the one it last had on the battlefield.
        Scenario::new("Noxious Gearhulk gains life for an unearthed creature that is exiled")
            .interaction(&[Card::DregscapeZombie])
            .battlefield(P0, LANDS)
            .graveyard(P0, &[Card::DregscapeZombie])
            .hand(P0, &[HULK])
            .actions(&[
                ME.activates(Card::DregscapeZombie, 0),
                Resolve,
                ME.casts(HULK),
                Resolve,
                Resolve,
                ME.yes(),
                ME.has(Zone::Exile, Card::DregscapeZombie, 1),
                ME.life(21),
            ]),
    ];
}
