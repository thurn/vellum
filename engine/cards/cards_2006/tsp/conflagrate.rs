// Generated from the card store by `just card header`: notes go below the end marker.
//! Conflagrate {X}{X}{R}
//! Sorcery
//!
//! Conflagrate deals X damage divided as you choose among any number of targets.
//! Flashback—{R}{R}, Discard X cards. (You may cast this card from your graveyard for its flashback
//! cost. Then exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Conflagrate
    .casting(&[CastingOption::Flashback {
        cost: mana("{R}{R}"),
        parts: &[CostPart::discard_x()],
    }])
    .abilities(&[Ability::spell()
        .target(&TargetSpec {
            up_to_x: true,
            optional: true,
            ..TargetSpec::any_target()
        })
        .effect(&deal_x_divided())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CONFLAGRATE: &str = Card::Conflagrate;
    const MOUNTAIN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled(
            "Conflagrate cast with flashback discards X cards, deals X damage, and exiles itself",
        )
        .battlefield(P0, &[MOUNTAIN; 2])
        .hand(P0, &[MOUNTAIN; 2])
        .graveyard(P0, &[CONFLAGRATE])
        .actions(&[
            Action::Cast {
                player: P0,
                card: CONFLAGRATE,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.x(2),
            ME.target_count(1),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            ME.has(Zone::Exile, CONFLAGRATE, 1),
        ])];
}
