// Generated from the card store by `just card header`: notes go below the end marker.
//! Rapid Fire {3}{W}
//! Instant
//!
//! Cast this spell only before blockers are declared.
//! Target creature gains first strike until end of turn. If it doesn't have rampage, that creature
//! gains rampage 2 until end of turn. (Whenever the creature becomes blocked, it gets +2/+2 until
//! end of turn for each creature blocking it beyond the first.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RapidFire
    .cast_only_if(&during(
        None,
        TurnPoint::BeforeStep(TurnStep::DeclareBlockers),
    ))
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Not(&Condition::Is(target(), Filter::HasRampage)),
                &modify(target(), &[Modification::grant(0)], Duration::EndOfTurn),
            ),
        ]))])
    .grants(&[Ability::rampage(2)])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FIRE: &str = Card::RapidFire;
    const GIANT: &str = Card::CrawGiant;

    /// P0 has Rapid Fire and the mana for it, and P1 two creatures that can block.
    const ATTACKS: Scenario = Scenario::setup()
        .hand(P0, &[FIRE])
        .battlefield(P1, &[Prop::GreenCreature, Prop::Vanilla]);

    pub const SCENARIOS: &[Scenario] = &[
        ATTACKS
            .titled("A creature without rampage gets +2/+2 for its second blocker")
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::HillGiant,
                ],
            )
            .interaction(&[Card::HillGiant])
            .actions(&[
                ME.casts(FIRE),
                ME.targets(Card::HillGiant),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Card::HillGiant),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(1),
                Resolve,
                ME.pt(Card::HillGiant, 5, 5),
            ]),
        ATTACKS
            .titled("A creature with rampage keeps only its own")
            .interaction(&[GIANT])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    GIANT,
                ],
            )
            .actions(&[
                ME.casts(FIRE),
                ME.targets(GIANT),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GIANT),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(1),
                Resolve,
                ME.pt(GIANT, 8, 6),
            ]),
    ];
}
