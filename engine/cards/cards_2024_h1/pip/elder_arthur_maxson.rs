// Generated from the card store by `just card header`: notes go below the end marker.
//! Elder Arthur Maxson {1}{W}{B}
//! Legendary Creature — Human Knight, 4/2
//!
//! Creature tokens you control have training. (Whenever a creature token you control attacks with
//! another creature with greater power, put a +1/+1 counter on that token.)
//! Blind Betrayal — Sacrifice another creature: Elder Arthur Maxson gains indestructible until end
//! of turn.
// End of the generated card header.
// Provisional (unread 3b489ac102d5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElderArthurMaxson
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Token,
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::Types(Types::CREATURE),
        )]))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .flavor_words(&[FlavorWord::new(1, "Blind Betrayal")])
    .grants(&[Ability::TRAINING])
    .card();
