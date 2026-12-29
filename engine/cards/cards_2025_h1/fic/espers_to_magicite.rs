// Generated from the card store by `just card header`: notes go below the end marker.
//! Espers to Magicite {3}{B}
//! Instant
//!
//! Exile each opponent's graveyard. When you do, choose up to one target creature card exiled this
//! way. Create a token that's a copy of that card, except it's an artifact and it loses all other
//! card types.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EspersToMagicite
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            exile_linked(cards_in(Zone::Graveyard, &each_opponent(), Filter::Any)),
            Effect::Reflexive {
                condition: Some(Condition::Did),
                ability: AbilityIx::new(1),
                carrying: None,
                object: None,
            },
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec {
                optional: true,
                minimum: 0,
                ..TargetSpec::exiled_with_this(creature())
            })
            .effect(&create_copy_except(you(), target(), ExceptIx::new(0))),
    ])
    .excepts(&[CopyException(&[CopyChange::SetCardTypes(Types::ARTIFACT)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::EspersToMagicite;
    const BEAR: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Espers to Magicite exiles opponent graveyard and creates a noncreature artifact copy",
    )
    .hand(P0, &[SPELL])
    .battlefield(P0, &[Card::Swamp; 4])
    .graveyard(P1, &[BEAR])
    .actions(&[
        ME.casts(SPELL),
        Resolve,
        ME.answers(DecisionKind::TargetCount, Pick::Number { n: 1 }),
        Resolve,
        THEM.has(Zone::Exile, BEAR, 1),
        ME.controls(BEAR, 1),
        ME.creature(BEAR, false),
        ME.has_subtype(BEAR, Subtype::Bear, false),
    ])];
}
