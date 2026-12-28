// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitsune, Dragon's Daughter {4}{U}{U}
//! Legendary Creature — Fox Warlock Avatar, 6/6
//!
//! Vigilance
//! Whenever Kitsune enters or deals combat damage to a player, you may exchange control of two
//! other target creatures controlled by different players.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EXCHANGE: Effect = may(you(), &exchange_control(target(), target()));

const TWO_CREATURES: TargetSpec = TargetSpec::exactly(2, TargetKind::Permanent, creature())
    .other()
    .different(Quality::Controller);

pub static CARD: CardDef = Printed::KitsuneDragonsDaughter
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        when_enters(&EXCHANGE).target(&TWO_CREATURES),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TWO_CREATURES)
            .effect(&EXCHANGE)
            .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KITSUNE: &str = Card::KitsuneDragonsDaughter;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Kitsune exchanges creatures of two different opponents")
                .seats(3)
                .battlefield(P0, &[Card::Island; 6])
                .hand(P0, &[KITSUNE])
                .battlefield(P1, &[Prop::Vanilla])
                .battlefield(P2, &[Prop::GreenCreature])
                .actions(&[
                    ME.casts(KITSUNE),
                    Resolve,
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    ME.yes(),
                    Player(P1).controls(Prop::GreenCreature, 1),
                    Player(P2).controls(Prop::Vanilla, 1),
                ]),
        ];
}
