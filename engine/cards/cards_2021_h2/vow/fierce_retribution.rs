// Generated from the card store by `just card header`: notes go below the end marker.
//! Fierce Retribution {1}{W}
//! Instant
//!
//! Cleave {5}{W} (You may cast this spell for its cleave cost. If you do, remove the words in
//! square brackets.)
//! Destroy target [attacking] creature.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FierceRetribution
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Attacking,
            ])))
            .effect(&destroy(target())),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&destroy(target())),
    ])
    .casting(&[CastingOption::cleave(mana("{5}{W}"), 1)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RETRIBUTION: &str = Card::FierceRetribution;

    pub const SCENARIOS: &[Scenario] = &[
        // For {1}{W}, only an attacking creature can be its target: of P0's three creatures,
        // two attack and Grizzly Bears stays home, so two targets are offered.
        Scenario::new("Fierce Retribution for its mana cost destroys an attacker only")
            .battlefield(P0, &[Prop::Vanilla, Prop::Flier, Card::GrizzlyBears])
            .battlefield(P1, &[Card::Plains; 2])
            .hand(P1, &[RETRIBUTION])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.attacks_with(Prop::Flier),
                ME.done_attacking(),
                THEM.casts(RETRIBUTION),
                THEM.deciding(DecisionKind::Target, 2),
                THEM.targets(Prop::Vanilla),
                ME.controls(Prop::Vanilla, 0),
                ME.controls(Prop::Flier, 1),
                ME.controls(Card::GrizzlyBears, 1),
            ]),
        // It allows regeneration: a shielded attacking Drudge Skeletons regenerates and leaves
        // combat.
        Scenario::new("Fierce Retribution allows its target to regenerate")
            .interaction(&[Card::DrudgeSkeletons])
            .battlefield(P0, &[Card::DrudgeSkeletons, Card::Swamp])
            .battlefield(P1, &[Card::Plains; 2])
            .hand(P1, &[RETRIBUTION])
            .actions(&[
                ME.activates(Card::DrudgeSkeletons, 0),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::DrudgeSkeletons),
                THEM.casts(RETRIBUTION),
                THEM.has(Zone::Graveyard, RETRIBUTION, 1),
                ME.controls(Card::DrudgeSkeletons, 1),
                ME.attacking(Card::DrudgeSkeletons, 0),
            ]),
        // For its cleave cost, "attacking" is gone: P0 destroys P1's untapped creature in its
        // own main phase, with no combat at all.
        Scenario::new("Fierce Retribution cleaved destroys a creature that isn't attacking")
            .battlefield(P0, &[Card::Plains; 6])
            .hand(P0, &[RETRIBUTION])
            .battlefield(P1, &[Prop::Flier])
            .library(P1, &[Card::Island])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: RETRIBUTION,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                // Its one legal target is chosen without asking.
                Resolve,
                THEM.controls(Prop::Flier, 0),
                ME.has(Zone::Graveyard, RETRIBUTION, 1),
            ]),
    ];
}
