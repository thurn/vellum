// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Stolen Identity {3}{U}
//! Creature — Shapeshifter Wall, 0/0
//!
//! You may have this creature enter as a copy of any creature on the battlefield, except it's a
//! Wall in addition to its other types and has defender. When you do, tap the copied creature and
//! it doesn't untap during its controller's untap step for as long as you control this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static STAYS_TAPPED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::UntapInUntapStep(Objects::TriggeredOn),
    when: When::Never,
};

pub static CARD: CardDef = Printed::WallOfStolenIdentity
    .abilities(&[
        Ability::replacing(&Replacement::this_enters(Rewrite::EnterAsCopy {
            of: &Filter::Types(Types::CREATURE),
            zone: Zone::Battlefield,
            tapped: false,
            except: Some(ExceptIx::new(0)),
            when_you_do: Some(AbilityIx::new(1)),
            duration: Duration::Indefinite,
            type_counters: &[],
        })),
        // In it, `TriggeredOn` is the copied creature.
        Ability::triggered(&Trigger::REFLEXIVE).effect(&sequence(&[
            Effect::Tap(Objects::TriggeredOn),
            Effect::ChangeRule {
                rule: &STAYS_TAPPED,
                duration: Duration::WhileSource(SourceBound::YOU_CONTROL),
            },
        ])),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::And])
        .refers(&[(1, Reference::It)])])
    .excepts(&[CopyException(&[
        CopyChange::AddSubtype(Subtype::Wall),
        CopyChange::AddKeywords(Keywords::DEFENDER),
    ])])
    .card();
