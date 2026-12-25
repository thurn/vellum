// Generated from the card store by `just card header`: notes go below the end marker.
//! Tenured Concocter {4}{G}
//! Creature — Troll Druid, 4/5
//!
//! Vigilance
//! Whenever this creature becomes the target of a spell or ability an opponent controls, you may
//! draw a card.
//! Infusion — This creature gets +2/+0 as long as you gained life this turn.
// End of the generated card header.
// Provisional (unread 32d1cc18092f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TenuredConcocter
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BecomesTargetOfSpellOrAbility,
                    vellum_card::Subject::This,
                )
                .whose(Players::EachOpponent)
            },
        )
        .effect(&may(you(), &draw(you(), 1))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Infusion")])
    .card();
