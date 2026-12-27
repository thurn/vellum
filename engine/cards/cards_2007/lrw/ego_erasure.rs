// Generated from the card store by `just card header`: notes go below the end marker.
//! Ego Erasure {2}{U}
//! Kindred Instant — Shapeshifter
//!
//! Changeling (This card is every creature type.)
//! Creatures target player controls get -2/-0 and lose all creature types until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EgoErasure
    .keywords(Keywords::CHANGELING)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&modify(
            permanents_controlled_by(&target_player(), creature()),
            &[
                Modification::ModifyPt(-2, 0),
                Modification::LoseCreatureTypes,
            ],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ERASURE: &str = Card::EgoErasure;
    const BEARS: &str = Card::GrizzlyBears;
    const CHANGELING: &str = Card::WoodlandChangeling;
    const VAULT: &str = Card::Mutavault;
    const MYR: &str = Card::OmegaMyr;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("only the target player's creatures shrink and lose their creature types")
            .interaction(&[CHANGELING])
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(P0, &[Card::Island, Card::Island, Card::Island, BEARS])
            .battlefield(P1, &[BEARS, CHANGELING])
            .hand(P0, &[ERASURE])
            .actions(&[
                ME.casts(ERASURE),
                ME.targets_player(THEM),
                Resolve,
                THEM.pt(BEARS, 0, 2),
                THEM.has_subtype(BEARS, Subtype::Bear, false),
                THEM.pt(CHANGELING, 0, 2),
                THEM.has_subtype(CHANGELING, Subtype::Shapeshifter, false),
                ME.pt(BEARS, 2, 2),
                ME.has_subtype(BEARS, Subtype::Bear, true),
                advance_to(2, TurnStep::Upkeep),
                THEM.pt(BEARS, 2, 2),
                THEM.has_subtype(CHANGELING, Subtype::Shapeshifter, true),
            ]),
        Scenario::new("an artifact creature and a land creature stay what else they are")
            .interaction(&[VAULT, MYR, Card::Shatter])
            .at(2, P1, TurnStep::PostcombatMain)
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[VAULT, Card::Island, MYR])
            .hand(P0, &[ERASURE, Card::Shatter])
            .actions(&[
                THEM.activates(VAULT, 1),
                Resolve,
                THEM.passes(),
                ME.casts(ERASURE),
                ME.targets_player(THEM),
                Resolve,
                THEM.has_subtype(VAULT, Subtype::Shapeshifter, false),
                THEM.creature(VAULT, true),
                THEM.pt(VAULT, 0, 2),
                THEM.has_subtype(MYR, Subtype::Myr, false),
                THEM.passes(),
                ME.casts(Card::Shatter),
                Resolve,
                THEM.has(Zone::Graveyard, MYR, 1),
            ]),
    ];
}
