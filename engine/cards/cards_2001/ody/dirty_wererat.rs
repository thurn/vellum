// Generated from the card store by `just card header`: notes go below the end marker.
//! Dirty Wererat {3}{B}
//! Creature — Human Rat Minion, 2/3
//!
//! {B}, Discard a card: Regenerate this creature.
//! Threshold — As long as there are seven or more cards in your graveyard, this creature gets +2/+2
//! and can't block.
// End of the generated card header.
// Provisional (unread f10e9fbc5400, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DirtyWererat
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::discard(Filter::Any)]))
            .effect(&regenerate(this())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            )),
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        ))
        .in_paragraph_before(),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();
