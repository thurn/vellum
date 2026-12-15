// Generated from the card store by `just card header`: notes go below the end marker.
//! Healing Technique {3}{G}
//! Sorcery
//!
//! Demonstrate (When you cast this spell, you may copy it. If you do, choose an opponent to also
//! copy it. Players may choose new targets for their copies.)
//! Return target card from your graveyard to your hand. You gain life equal to that card's mana
//! value. Exile Healing Technique.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HealingTechnique
    .abilities(&[
        Ability::DEMONSTRATE,
        Ability::spell()
            .target(&TargetSpec::graveyard_card(yours()))
            .effect(&sequence(&[
                return_to_hand(target()),
                Effect::GainLife {
                    player: you(),
                    amount: Amount::ManaValue(target()),
                },
                exile(this()),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TECHNIQUE: &str = Card::HealingTechnique;

    pub const SCENARIOS: &[Scenario] = &[
        // Demonstrated: opponent's copy resolves first, then caster's copy, then original;
        // the original is exiled and the copies cease to exist.
        Scenario::new("Healing Technique demonstrated: opponent copy resolves first, then caster copy, then original")
            .battlefield(P0, &[Card::Forest; 4])
            .hand(P0, &[TECHNIQUE])
            .graveyard(P0, &[Prop::Flier, Prop::Vanilla])
            .graveyard(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(TECHNIQUE),
                ME.targets(Prop::Flier),
                Resolve,
                ME.yes(),
                ME.targets(Prop::Vanilla),
                THEM.targets(Prop::GreenCreature),
                Resolve,
                THEM.has(Zone::Hand, Prop::GreenCreature, 1),
                THEM.life(22),
                ME.life(20),
                Resolve,
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                ME.life(22),
                Resolve,
                ME.has(Zone::Hand, Prop::Flier, 1),
                ME.life(25),
                ME.has(Zone::Exile, TECHNIQUE, 1),
                ME.has(Zone::Graveyard, TECHNIQUE, 0),
                THEM.has(Zone::Exile, TECHNIQUE, 0),
                stack(0),
            ]),
        // Declined: no copies are made, and the original is exiled.
        Scenario::new("Healing Technique not demonstrated makes no copies and exiles itself")
            .battlefield(P0, &[Card::Forest; 4])
            .hand(P0, &[TECHNIQUE])
            .graveyard(P0, &[Prop::Flier, Prop::Vanilla])
            .graveyard(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(TECHNIQUE),
                ME.targets(Prop::Flier),
                Resolve,
                ME.no(),
                stack(1),
                Resolve,
                ME.has(Zone::Hand, Prop::Flier, 1),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.life(23),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                THEM.life(20),
                ME.has(Zone::Exile, TECHNIQUE, 1),
                ME.has(Zone::Graveyard, TECHNIQUE, 0),
            ]),
        Scenario::new("A counterspell cast in response to Healing Technique does not demonstrate")
            .battlefield(P0, &[Card::Forest; 4])
            .battlefield(P1, &[Card::Island; 2])
            .hand(P0, &[TECHNIQUE])
            .hand(P1, &[Prop::Instant])
            .graveyard(P0, &[Prop::Flier])
            .actions(&[
                ME.casts(TECHNIQUE),
                Resolve,
                ME.no(),
                THEM.casts(Prop::Instant),
                ME.has(Zone::Graveyard, TECHNIQUE, 1),
                ME.has(Zone::Graveyard, Prop::Flier, 1),
            ]),
    ];
}
