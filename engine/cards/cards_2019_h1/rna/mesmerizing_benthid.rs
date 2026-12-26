// Generated from the card store by `just card header`: notes go below the end marker.
//! Mesmerizing Benthid {3}{U}{U}
//! Creature — Octopus, 4/5
//!
//! When this creature enters, create two 0/2 blue Illusion creature tokens with "Whenever this
//! token blocks a creature, that creature doesn't untap during its controller's next untap step."
//! This creature has hexproof as long as you control an Illusion.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Mesmerizing Benthid
static ILLUSION: CardDef = Token::IllusionToken
    .abilities(&[
        Ability::triggered(&const { Trigger::blocks_a(&Filter::Types(Types::CREATURE)) })
            .effect(&skip_next_untap(Objects::TriggeredOn)),
    ])
    .card();

pub static CARD: CardDef = Printed::MesmerizingBenthid
    .abilities(&[
        when_enters(&create_tokens(you(), &ILLUSION, 2)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Illusion),
                    yours(),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
    ])
    .card()
    .creating(&[&ILLUSION]);
