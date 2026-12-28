// Generated from the card store by `just card header`: notes go below the end marker.
//! Chain of Plasma {1}{R}
//! Instant
//!
//! Chain of Plasma deals 3 damage to any target. Then that player or that permanent's controller
//! may discard a card. If the player does, they may copy this spell and may choose a new target for
//! that copy.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const THEY: Players = Players::TargetOrController(SpecIx::new(0));

pub static CARD: CardDef = Printed::ChainOfPlasma
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            may_pay_cost(THEY, Cost::part(&CostPart::discard(Filter::Any))),
            if_then(
                Condition::Did,
                &may(THEY, &copy_spell_for(THEY, Objects::This)),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PLASMA: &str = Card::ChainOfPlasma;

    pub const SCENARIOS: &[Scenario] = &[
        // The controller of the creature dealt damage is offered the discard and the copy.
        Scenario::new("Chain of Plasma lets a creature's controller discard to copy it")
            .battlefield(P0, &[Card::Mountain; 2])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[PLASMA])
            .hand(P1, &[Prop::Sorcery])
            .actions(&[
                ME.casts(PLASMA),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.yes(),
                THEM.yes(),
                THEM.targets_player(ME),
                Resolve,
                ME.life(17),
                THEM.has_cards(Zone::Hand, 0),
            ]),
        Scenario::new("Chain of Plasma makes no copy when the player declines to discard")
            .battlefield(P0, &[Card::Mountain; 2])
            .hand(P0, &[PLASMA])
            .hand(P1, &[Prop::Sorcery])
            .actions(&[
                ME.casts(PLASMA),
                ME.targets_player(THEM),
                Resolve,
                THEM.no(),
                THEM.life(17),
                THEM.has(Zone::Graveyard, Prop::Sorcery, 0),
            ]),
    ];
}
