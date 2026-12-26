// Generated from the card store by `just card header`: notes go below the end marker.
//! Ureni's Rebuff {1}{U}
//! Sorcery
//!
//! Return target creature to its owner's hand.
//! Harmonize {5}{U} (You may cast this card from your graveyard for its harmonize cost. You may tap
//! a creature you control to reduce that cost by {X}, where X is its power. Then exile this spell.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrenisRebuff
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&return_to_hand(target()))])
    .casting(&[CastingOption::harmonize(mana("{5}{U}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HARMONIZE: Action = Action::Cast {
        player: P0,
        card: Card::UrenisRebuff,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        // The targets are announced before the total cost is found (CR 601.2c, CR 601.2f), so
        // before the creature to tap is chosen. In a game where a rule prices spells by what they
        // target, each target was checked against {5}{U} in full. Three lands don't pay that, so
        // no target was offered and the game stopped there.
        Scenario::new("A target is offered before the creature that pays for it is chosen")
            .interaction(&[Card::KillianInkDuelist])
            .battlefield(P0, &[Card::Island, Card::Island, Card::Island, Prop::Flier])
            .battlefield(P1, &[Card::KillianInkDuelist])
            .graveyard(P0, &[Card::UrenisRebuff])
            .actions(&[
                HARMONIZE,
                ME.targets(Card::KillianInkDuelist),
                Resolve,
                ME.tapped(Prop::Flier, 1),
                ME.tapped(Card::Island, 3),
                THEM.has(Zone::Hand, Card::KillianInkDuelist, 1),
                ME.has(Zone::Exile, Card::UrenisRebuff, 1),
            ]),
        // Killian's {2} less and the tapped creature's {3} less leave {U}, which one land pays. The
        // cast was once refused because {5}{U} less {3} alone can't be paid.
        Scenario::new("A target that lowers the cost is offered beside the creature that pays")
            .interaction(&[Card::KillianInkDuelist])
            .battlefield(P0, &[Card::Island, Prop::Flier, Card::KillianInkDuelist])
            .graveyard(P0, &[Card::UrenisRebuff])
            .actions(&[
                HARMONIZE,
                ME.targets(Card::KillianInkDuelist),
                Resolve,
                ME.tapped(Prop::Flier, 1),
                ME.has(Zone::Hand, Card::KillianInkDuelist, 1),
                ME.has(Zone::Exile, Card::UrenisRebuff, 1),
            ]),
    ];
}
