// Generated from the card store by `just card header`: notes go below the end marker.
//! Tephraderm {4}{R}
//! Creature — Beast, 4/5
//!
//! Whenever a creature deals damage to this creature, this creature deals that much damage to that
//! creature.
//! Whenever a spell deals damage to this creature, this creature deals that much damage to that
//! spell's controller.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

/// "Whenever a creature deals damage to this creature".
const CREATURE_DAMAGES_THIS: Trigger = Trigger::deals_damage(
    Subject::A(creature()),
    Dealing::Any,
    DealtTo::Permanent(&Filter::OneOf(&Objects::This)),
);

/// "Whenever a spell deals damage to this creature": only a spell deals damage from the stack.
const SPELL_DAMAGES_THIS: Trigger = Trigger::deals_damage(
    Subject::A(Filter::InZone(Zone::Stack)),
    Dealing::Any,
    DealtTo::Permanent(&Filter::OneOf(&Objects::This)),
);

pub static CARD: CardDef = Printed::Tephraderm
    .abilities(&[
        Ability::triggered(&CREATURE_DAMAGES_THIS).effect(&damage_from(
            this(),
            &Recipients::Permanents(that_source()),
            Amount::Carried,
        )),
        Ability::triggered(&SPELL_DAMAGES_THIS).effect(&damage_from(
            this(),
            // The spell may have resolved by now, so the trigger recorded its controller.
            &Recipients::Players(Players::ThatPlayer),
            Amount::Carried,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Tephraderm damages a creature that damages it")
            .interaction(&[Card::ProdigalSorcerer])
            .battlefield(P0, &[Card::Tephraderm])
            .battlefield(P1, &[Card::ProdigalSorcerer])
            .actions(&[
                THEM.activates(Card::ProdigalSorcerer, 0),
                THEM.targets(Card::Tephraderm),
                Resolve,
                THEM.has(Zone::Graveyard, Card::ProdigalSorcerer, 1),
                THEM.life(20),
            ]),
        Scenario::new(
            "Tephraderm damages a resolved spell's controller, even as it takes lethal damage",
        )
        .interaction(&[Card::LightningBolt])
        .battlefield(P0, &[Card::Tephraderm])
        .hand(P1, &[Card::LightningBolt, Card::LightningBolt])
        .battlefield(P1, &[Card::Mountain, Card::Mountain])
        .actions(&[
            THEM.casts(Card::LightningBolt),
            THEM.targets(Card::Tephraderm),
            Resolve,
            Resolve,
            THEM.life(17),
            ME.passes(),
            THEM.casts(Card::LightningBolt),
            THEM.targets(Card::Tephraderm),
            // With nothing left to do, nobody is asked before the trigger resolves too.
            Resolve,
            THEM.life(14),
            ME.has(Zone::Graveyard, Card::Tephraderm, 1),
        ]),
    ];
}
