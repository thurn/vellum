// Generated from the card store by `just card header`: notes go below the end marker.
//! Childhood Horror {3}{B}
//! Creature — Horror, 2/2
//!
//! Flying
//! Threshold — As long as there are seven or more cards in your graveyard, this creature gets +2/+2
//! and can't block.
// End of the generated card header.
// Provisional (unread 068ff24ba73b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChildhoodHorror
    .keywords(Keywords::FLYING)
    .abilities(&[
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
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .card();
