// Generated from the card store by `just card header`: notes go below the end marker.
//! Jester's Scepter {3}
//! Artifact
//!
//! When this artifact enters, exile the top five cards of target player's library face down. You
//! may look at those cards for as long as they remain exiled.
//! {2}, {T}, Put a card exiled with this artifact into its owner's graveyard: Counter target spell
//! if it has the same name as that card.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JestersScepter
    .abilities(&[
        when_enters(&Effect::Keyword(&KeywordEffect::FaceDown(
            FaceDownEffect::ExileFaceDownLinkedSeenBy {
                cards: top_of_library(&target_player(), 5),
                viewer: you(),
            },
        )))
        .target(&TargetSpec::player()),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::TAP, CostPart::exiled_with_this_to_graveyard()],
        ))
        .target(&TargetSpec::spell())
        .effect(&if_then(
            Condition::Is(
                target(),
                Filter::SameNameAs(&Objects::Paid(CostAction::PutExiledWithThis)),
            ),
            &counter(target()),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SCEPTER: &str = Card::JestersScepter;
    const ELK: &str = Prop::Vanilla;
    const FIRE_ICE: &str = Card::FireIce;

    pub const SCENARIOS: &[Scenario] = &[
        // The exiled cards are known to the player who exiled them, so each is offered as itself.
        Scenario::new("Jester's Scepter exiles five cards and counters a spell named like one")
            .battlefield(P0, &[Card::Island; 5])
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P0, &[SCEPTER])
            .hand(P1, &[ELK])
            .library(P0, &[Card::Island, Card::Island])
            .library(
                P1,
                &[
                    Card::Swamp,
                    ELK,
                    Card::Plains,
                    Card::Forest,
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.casts(SCEPTER),
                Resolve,
                ME.targets_player(THEM),
                Resolve,
                THEM.has_cards(Zone::Exile, 5),
                THEM.has_cards(Zone::Library, 2),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(ELK),
                ME.activates(SCEPTER, 1),
                ME.picks(ELK),
                // Nobody can respond, so the ability resolves at once.
                THEM.has(Zone::Graveyard, ELK, 2),
                THEM.controls(ELK, 0),
                THEM.has_cards(Zone::Exile, 4),
            ]),
        // Ruling: any exiled card may pay and any spell may be the target: "If they don’t have the
        // same name, the effect does nothing."
        Scenario::new("Jester's Scepter does nothing to a spell with another name")
            .permanents(
                P0,
                &[
                    Permanent::new(SCEPTER).exiled_with(&[ELK, Card::Swamp]),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                ],
            )
            .battlefield(P1, &[Card::Island, Card::Island])
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P1, &[ELK])
            .actions(&[
                THEM.casts(ELK),
                ME.activates(SCEPTER, 1),
                ME.picks(Card::Swamp),
                Resolve,
                THEM.controls(ELK, 1),
            ]),
        // Ruling: a split card in the graveyard has both names, so it counters either half.
        Scenario::new("Jester's Scepter counters half of a split card with the split card")
            .interaction(&[FIRE_ICE])
            .permanents(
                P0,
                &[
                    Permanent::new(SCEPTER).exiled_with(&[FIRE_ICE]),
                    Permanent::new(Card::Island),
                    Permanent::new(Card::Island),
                ],
            )
            .battlefield(P1, &[Card::Island, Card::Island])
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P1, &[FIRE_ICE])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                THEM.casts_face(FIRE_ICE, FaceIx::BACK),
                THEM.targets(SCEPTER),
                ME.activates(SCEPTER, 1),
                THEM.has(Zone::Graveyard, FIRE_ICE, 1),
                // Ice did not resolve: "Draw a card."
                THEM.has_cards(Zone::Hand, 0),
                ME.has(Zone::Graveyard, FIRE_ICE, 1),
                stack(0),
            ]),
        Scenario::new("Jester's Scepter can't be activated with no card exiled with it")
            .battlefield(P0, &[SCEPTER, Card::Island, Card::Island])
            .battlefield(P1, &[Card::Island, Card::Island])
            .exile(P1, &[Card::Swamp])
            .hand(P0, &[Prop::Instant])
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P1, &[ELK])
            .actions(&[THEM.casts(ELK), ME.can_activate(SCEPTER, false)]),
    ];
}
