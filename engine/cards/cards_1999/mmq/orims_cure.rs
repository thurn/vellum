// Generated from the card store by `just card header`: notes go below the end marker.
//! Orim's Cure {1}{W}
//! Instant
//!
//! If you control a Plains, you may tap an untapped creature you control rather than pay this
//! spell's mana cost.
//! Prevent the next 4 damage that would be dealt to any target this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrimsCure
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&prevent_next_damage_to_any_target(4))])
    .casting(&[CastingOption::alternative_if(
        &exists(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Plains),
        ]))),
        ManaCost::NONE,
        &[CostPart::tap_n(creature(), 1)],
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CURE: Action = Action::Cast {
        player: P0,
        card: Card::OrimsCure,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Orim's Cure taps its one untapped creature in response to damage")
            .interaction(&[Card::WalkingCorpse, Card::LightningBolt])
            .permanents(P0, &[Permanent::new(Card::GrizzlyBears).tapped()])
            .battlefield(P0, &[Card::Plains, Card::WalkingCorpse])
            .hand(P0, &[Card::OrimsCure])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .actions(&[
                ME.passes(),
                THEM.casts(Card::LightningBolt),
                THEM.targets(Card::GrizzlyBears),
                CURE,
                ME.targets(Card::GrizzlyBears),
                ME.tapped(Card::WalkingCorpse, 1),
                ME.tapped(Card::Plains, 0),
                ME.controls(Card::GrizzlyBears, 1),
            ]),
        Scenario::new("Orim's Cure taps a lone creature to protect a player")
            .battlefield(P0, &[Card::Plains, Card::GrizzlyBears])
            .hand(P0, &[Card::OrimsCure])
            .actions(&[
                CURE,
                ME.targets_player(ME),
                ME.tapped(Card::GrizzlyBears, 1),
                ME.tapped(Card::Plains, 0),
            ]),
    ];
}
