// Generated from the card store by `just card header`: notes go below the end marker.
//! Animus of Predation {4}{G}
//! Creature — Avatar, 4/4
//!
//! Draft this card face up.
//! As you draft a card, you may remove it from the draft face up. (It isn't in your card pool.)
//! If you removed a creature card with flying from the draft with cards named Animus of Predation,
//! this creature has flying. The same is true for first strike, double strike, deathtouch, haste,
//! hexproof, indestructible, lifelink, menace, reach, and vigilance.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The keywords it names. One of them, hexproof, takes each "hexproof from [quality]" of a card
/// as that same ability, as its ruling says.
const NAMED: Keywords = Keywords::FLYING
    .union(Keywords::FIRST_STRIKE)
    .union(Keywords::DOUBLE_STRIKE)
    .union(Keywords::DEATHTOUCH)
    .union(Keywords::HASTE)
    .union(Keywords::HEXPROOF_FAMILY)
    .union(Keywords::INDESTRUCTIBLE)
    .union(Keywords::LIFELINK)
    .union(Keywords::MENACE)
    .union(Keywords::REACH)
    .union(Keywords::VIGILANCE);

pub static CARD: CardDef = Printed::AnimusOfPredation
    .abilities(&[
        Ability::drafting(&Drafting::FaceUp),
        Ability::drafting(&Drafting::RemoveDraftedFaceUp),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::BorrowKeywords {
                keywords: NAMED,
                from: &LentFrom::RemovedFromDraft(Card::AnimusOfPredation),
            }],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ANIMUS: &str = Card::AnimusOfPredation;

    const fn removed(removed_face_up: &'static [&'static str]) -> DraftNotes {
        DraftNotes {
            card: Card::AnimusOfPredation,
            removed_face_up,
            ..DraftNotes::NONE
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("With no card removed, Animus of Predation has no keyword")
            .battlefield(P0, &[ANIMUS])
            .actions(&[
                ME.attacks_with(ANIMUS),
                advance_to(1, TurnStep::PostcombatMain),
                ME.tapped(ANIMUS, 1),
                ME.life(20),
                THEM.life(16),
            ]),
        // Serra Angel has flying and vigilance, and Raging Goblin has haste.
        Scenario::new("It has the keywords of each creature card its controller removed")
            .noted_draft(P0, &[removed(&[Card::SerraAngel, Card::RagingGoblin])])
            .hand(P0, &[ANIMUS])
            .battlefield(P0, &[Card::Forest; 5])
            .battlefield(P1, &[Card::GrizzlyBears])
            .actions(&[
                ME.casts(ANIMUS),
                Resolve,
                ME.passes(),
                ME.attacks_with(ANIMUS),
                advance_to(1, TurnStep::PostcombatMain),
                ME.tapped(ANIMUS, 0),
                THEM.life(16),
            ]),
        // No other card in these games has menace, deathtouch or hexproof.
        Scenario::new("The menace of a removed card keeps one creature from blocking")
            .noted_draft(P0, &[removed(&[Card::BoggartBrute])])
            .battlefield(P0, &[ANIMUS])
            .battlefield(P1, &[Card::GrizzlyBears])
            .actions(&[
                ME.attacks_with(ANIMUS),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(16),
            ]),
        Scenario::new("The deathtouch of a removed card destroys a larger blocker")
            .noted_draft(P0, &[removed(&[Card::TyphoidRats])])
            .battlefield(P0, &[ANIMUS])
            .battlefield(P1, &[Card::SiegeMastodon])
            .actions(&[
                ME.attacks_with(ANIMUS),
                THEM.chooses(DecisionKind::Blocker, Card::SiegeMastodon),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.has(Zone::Graveyard, Card::SiegeMastodon, 1),
            ]),
        Scenario::new("The hexproof of a removed card keeps an opponent from targeting it")
            .interaction(&[Card::LightningBolt])
            .noted_draft(P0, &[removed(&[Card::GladecoverScout])])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[ANIMUS])
            .hand(P1, &[Card::LightningBolt, Card::Mountain])
            .battlefield(P1, &[Card::Mountain])
            .actions(&[
                THEM.casts(Card::LightningBolt),
                THEM.deciding(DecisionKind::Target, 2),
            ]),
        Scenario::new("A stolen Animus of Predation has what its new controller removed")
            .interaction(&[Card::RiseFromTheGrave])
            .noted_draft(P0, &[removed(&[Card::RagingGoblin])])
            .noted_draft(P1, &[removed(&[Card::SerraAngel])])
            .hand(P0, &[Card::RiseFromTheGrave])
            .battlefield(P0, &[Card::Swamp; 5])
            .graveyard(P1, &[ANIMUS])
            .actions(&[
                ME.casts(Card::RiseFromTheGrave),
                Resolve,
                ME.passes(),
                ME.attacks_with(ANIMUS),
                advance_to(1, TurnStep::PostcombatMain),
                ME.tapped(ANIMUS, 1),
                THEM.life(16),
            ]),
    ];
}
