// Generated from the card store by `just card header`: notes go below the end marker.
//! Tomb Tyrant {3}{B}
//! Creature — Zombie Noble, 3/3
//!
//! Other Zombies you control get +1/+1.
//! {2}{B}, {T}, Sacrifice a creature: Return a Zombie creature card at random from your graveyard
//! to the battlefield. Activate only during your turn and only if there are at least three Zombie
//! creature cards in your graveyard.
// End of the generated card header.

use crate::prelude::*;

const ZOMBIE_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Subtype(Subtype::Zombie),
]);

static ZOMBIE_CARDS: Objects = cards_in(Zone::Graveyard, &Players::You, ZOMBIE_CREATURE);

pub static CARD: CardDef = Printed::TombTyrant
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Zombie),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[CostPart::TAP, CostPart::sacrifice(creature())],
        ))
        .only_if(&Condition::All(&[
            Condition::TurnOf(Players::You),
            Condition::Compare(
                Amount::Count(&ZOMBIE_CARDS),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ),
        ]))
        .effect(&sequence(&[
            choose_at_random(cards_in(Zone::Graveyard, &you(), ZOMBIE_CREATURE)),
            return_to_battlefield(those()),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
