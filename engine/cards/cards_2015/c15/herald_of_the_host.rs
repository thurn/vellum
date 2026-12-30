// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of the Host {3}{W}{W}
//! Creature — Angel, 4/4
//!
//! Flying, vigilance
//! Myriad (Whenever this creature attacks, for each opponent other than defending player, you may
//! create a token copy that's tapped and attacking that player or a planeswalker they control.
//! Exile the tokens at end of combat.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeraldOfTheHost
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::myriad()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HERALD: &str = Card::HeraldOfTheHost;
    const ASSAULT: &str = Card::RelentlessAssault;
    const MOUNTAIN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Herald of the Host makes a new myriad token in an extra combat")
                .seats(3)
                .at(1, P0, TurnStep::PrecombatMain)
                .interaction(&[ASSAULT])
                .battlefield(P0, &[HERALD, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
                .hand(P0, &[ASSAULT])
                .actions(&[
                    ME.passes(),
                    ME.attacks_with(HERALD),
                    ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                    Resolve,
                    ME.yes(),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(16),
                    Player(P2).life(16),
                    ME.controls(HERALD, 1),
                    ME.casts(ASSAULT),
                    Resolve,
                    ME.passes(),
                    ME.attacks_with(HERALD),
                    ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                    Resolve,
                    ME.yes(),
                    advance_to(1, TurnStep::End),
                    THEM.life(12),
                    Player(P2).life(12),
                    ME.controls(HERALD, 1),
                ]),
        ];
}
