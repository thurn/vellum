// Generated from the card store by `just card header`: notes go below the end marker.
//! Erebos's Titan {1}{B}{B}{B}
//! Creature — Giant, 5/5
//!
//! As long as your opponents control no creatures, this creature has indestructible. (Damage and
//! effects that say "destroy" don't destroy it.)
//! Whenever a creature card leaves an opponent's graveyard, you may discard a card. If you do,
//! return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::ErebossTitan
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                }),
                Comparison::Equal,
                Amount::Fixed(0),
            )),
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::LeavesGraveyard,
                Subject::A(Filter::Types(Types::CREATURE)),
            )
            .whose(Players::EachOpponent),
        )
        .in_graveyard()
        .effect(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &return_to_hand(this())),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
