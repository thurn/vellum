// Generated from the card store by `just card header`: notes go below the end marker.
//! Magmatic Channeler {1}{R}
//! Creature — Human Wizard, 1/3
//!
//! As long as there are four or more instant and/or sorcery cards in your graveyard, this creature
//! gets +3/+1.
//! {T}, Discard a card: Exile the top two cards of your library, then choose one of them. You may
//! play that card this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagmaticChanneler
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                )),
                Comparison::AtLeast,
                Amount::Fixed(4),
            )),
            modifications: &[Modification::ModifyPt(3, 1)],
        }),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::discard(Filter::Any),
        ]))
        .effect(&sequence(&[
            exile(top_of_library(&you(), 2)),
            choose(you(), those(), Prompt::new(Purpose::Choose).most(1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .card();
