// Generated from the card store by `just card header`: notes go below the end marker.
//! Doctor Doom, King of Latveria {1}{U}{B}{R}
//! Legendary Creature — Human Noble Villain, 3/3
//!
//! Whenever you discard one or more land cards, each opponent loses 2 life.
//! At the beginning of combat on your turn, target Villain you control gains menace until end of
//! turn. It connives. (Draw a card, then discard a card. If you discarded a nonland card, put a
//! +1/+1 counter on that creature.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRIGGER_0: Trigger = Trigger::of(
    TriggerEvent::Discards,
    vellum_card::Subject::A(Filter::Types(Types::LAND)),
)
.whose(Players::You)
.batched();

pub static CARD: CardDef = Printed::DoctorDoomKingOfLatveria
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&lose_life(Players::EachOpponent, 2)),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Villain),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::MENACE)],
                    Duration::EndOfTurn,
                ),
                Effect::Keyword(&KeywordEffect::Connive {
                    objects: target(),
                    count: Amount::Fixed(1),
                }),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
