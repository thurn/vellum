// Generated from the card store by `just card header`: notes go below the end marker.
//! Putrid Imp {B}
//! Creature — Zombie Imp, 1/1
//!
//! Discard a card: This creature gains flying until end of turn.
//! Threshold — As long as there are seven or more cards in your graveyard, this creature gets +1/+1
//! and can't block.
// End of the generated card header.
// Provisional (unread 768dc9e8624e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PutridImp
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            )),
            modifications: &[Modification::ModifyPt(1, 1)],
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
