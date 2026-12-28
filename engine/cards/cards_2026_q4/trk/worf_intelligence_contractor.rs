// Generated from the card store by `just card header`: notes go below the end marker.
//! Worf, Intelligence Contractor {2}{R}
//! Legendary Creature — Klingon Warrior Spy, 3/2
//!
//! When Worf enters, for each opponent, gain control of up to one target creature that player
//! controls with mana value 3 or less until end of turn. Untap those creatures. Until end of turn,
//! they become Warriors in addition to their other types and gain haste.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WorfIntelligenceContractor
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most(3)]),
            )
            .for_each_opponent(),
        )
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[
                    Modification::AddSubtype(Subtype::Warrior),
                    Modification::AddKeywords(Keywords::HASTE),
                ],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::WorfIntelligenceContractor;
    const BEARS: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("an opposing creature is borrowed until end of turn and made a Warrior")
        .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[SELF])
        .actions(&[
            ME.casts(SELF),
            Resolve,
            ME.answers(DecisionKind::TargetCount, Pick::Number { n: 1 }),
            Resolve,
            ME.controls(BEARS, 1),
            ME.has_subtype(BEARS, Subtype::Warrior, true),
        ])];
}
