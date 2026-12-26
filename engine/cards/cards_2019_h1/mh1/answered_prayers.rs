// Generated from the card store by `just card header`: notes go below the end marker.
//! Answered Prayers {1}{W}{W}
//! Enchantment
//!
//! Whenever a creature you control enters, you gain 1 life. If this enchantment isn't a creature,
//! it becomes a 3/3 Angel creature with flying in addition to its other types until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnsweredPrayers
    .abilities(&[Ability::triggered(&Trigger::of(
        vellum_card::TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::All(&[Filter::Types(Types::CREATURE), yours()])),
    ))
    .effect(&sequence(&[
        gain_life(you(), 1),
        if_then(
            Condition::Not(&Condition::Is(this(), Filter::Types(Types::CREATURE))),
            &modify(
                this(),
                &[
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Angel),
                    Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
