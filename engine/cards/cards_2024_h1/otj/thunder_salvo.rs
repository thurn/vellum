// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunder Salvo {1}{R}
//! Instant
//!
//! Thunder Salvo deals X damage to target creature, where X is 2 plus the number of other spells
//! you've cast this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderSalvo
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Plus(2, &Amount::OTHER_SPELLS_CAST),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SALVO: &str = Card::ThunderSalvo;
    /// A 6/4, which survives 3 damage and dies to 4.
    const WURM: &str = Card::CrawWurm;

    pub const SCENARIOS: &[Scenario] = &[
        // Arcane Proxy's ability copies the card in the graveyard and casts the copy (CR
        // 707.12), so the copy is one of P0's two spells and counts one other: the Proxy.
        Scenario::new("a cast copy does not count itself among the other spells")
            .interaction(&[Card::ArcaneProxy])
            .battlefield(P0, &[Card::Island; 3])
            .hand(P0, &[Card::ArcaneProxy])
            .graveyard(P0, &[SALVO])
            .battlefield(P1, &[WURM])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: Card::ArcaneProxy,
                    face: FaceIx::PROTOTYPE,
                    costs: Castings::only(0),
                },
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::CastOffer, SALVO),
                ME.targets(WURM),
                Resolve,
                THEM.controls(WURM, 1),
            ]),
        // Twincast puts its copy on the stack without casting it (CR 707.10), so the copy
        // counts both spells P0 cast and deals 4 damage.
        Scenario::new("an uncast copy counts every spell cast this turn")
            .interaction(&[Card::Twincast])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[SALVO, Card::Twincast])
            .battlefield(P1, &[WURM])
            .actions(&[
                ME.casts(SALVO),
                ME.casts(Card::Twincast),
                ME.targets(SALVO),
                Resolve,
                ME.answers(DecisionKind::Target, Pick::Pass),
                Resolve,
                THEM.controls(WURM, 0),
            ]),
    ];
}
