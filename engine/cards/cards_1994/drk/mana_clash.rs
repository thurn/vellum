// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Clash {R}
//! Sorcery
//!
//! You and target opponent each flip a coin. Mana Clash deals 1 damage to each player whose coin
//! comes up tails. Repeat this process until both players' coins come up heads on the same flip.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaClash
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&Effect::Choice(ChoiceEffect::FlipUntilAllHeads {
            with: target_player(),
            damage: 1,
        }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CLASH: &str = Card::ManaClash;
    const EDGAR: &str = Card::EdgarKingOfFigaro;

    pub const SCENARIOS: &[Scenario] = &[
        // Edgar makes each player's first coins of the turn come up heads.
        Scenario::new("Mana Clash deals no damage when both first coins come up heads")
            .interaction(&[EDGAR])
            .battlefield(P0, &[Card::Mountain, EDGAR])
            .battlefield(P1, &[EDGAR])
            .hand(P0, &[CLASH])
            .actions(&[ME.casts(CLASH), Resolve, ME.life(20), THEM.life(20)]),
        // The process goes on after a player is at 0 life, who loses once the spell is done.
        Scenario::new("Mana Clash keeps flipping past 0 life")
            .seed(2)
            .life(P0, 1)
            .life(P1, 1)
            .battlefield(P0, &[Card::Mountain])
            .hand(P0, &[CLASH])
            .actions(&[
                ME.casts(CLASH),
                Resolve,
                ME.life(-2),
                THEM.life(-2),
                ends_in_draw(),
            ]),
    ];
}
