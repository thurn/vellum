// Generated from the card store by `just card header`: notes go below the end marker.
//! Blossoming Tortoise {2}{G}{G}
//! Creature — Turtle, 3/3
//!
//! Whenever this creature enters or attacks, mill three cards, then return a land card from your
//! graveyard to the battlefield tapped.
//! Activated abilities of lands you control cost {1} less to activate.
//! Land creatures you control get +1/+1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;
static PAIRED_EFFECT_0: Effect = sequence(&[
    mill(you(), 3),
    sequence(&[
        choose(
            you(),
            cards_in(Zone::Graveyard, &you(), Filter::Types(Types::LAND)),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        put_onto_battlefield(&PutOnto {
            tapped: true,
            ..onto_battlefield(those())
        }),
    ]),
]);

pub static CARD: CardDef = Printed::BlossomingTortoise
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
        Ability::rule_change(&RuleChange::ability_costs(
            Players::EachPlayer,
            AbilityCost {
                sources: AbilitySources::Matching(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
                mana_abilities: true,
                less: 1,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::Any,
                targeting: None,
            },
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::Then]),
        Wording::of(1).joined(&[Join::Then]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
