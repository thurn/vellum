// Generated from the card store by `just card header`: notes go below the end marker.
//! Ib Halfheart, Goblin Tactician {3}{R}
//! Legendary Creature — Goblin Advisor, 3/2
//!
//! Whenever another Goblin you control becomes blocked, sacrifice it. If you do, it deals 4 damage
//! to each creature blocking it.
//! Sacrifice two Mountains: Create two 1/1 red Goblin creature tokens.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;
// Token printings as made by: Ib Halfheart, Goblin Tactician
static GOBLIN: CardDef = Token::GoblinTokenR11.card();

pub static CARD: CardDef = Printed::IbHalfheartGoblinTactician
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::BecomesBlocked { by: None },
            Subject::Another(Filter::All(&[
                Filter::Subtype(Subtype::Goblin),
                Filter::Whose(&Players::You),
            ])),
        ))
        .effect(&sequence(&[
            sacrifice(Objects::TriggeredOn),
            if_then(
                if_you_do(),
                &Effect::Damage(DamageInstruction::DealDamageFrom {
                    from: Objects::TriggeredOn,
                    to: &Recipients::Permanents(permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::InCombatWith(CombatSide::Blocking, &Objects::TriggeredOn),
                    ]))),
                    amount: Amount::Fixed(4),
                }),
            ),
        ])),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_n(
            Filter::Subtype(Subtype::Mountain),
            2,
        )]))
        .effect(&create_tokens(you(), &GOBLIN, 2)),
    ])
    .card()
    .creating(&[&GOBLIN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
