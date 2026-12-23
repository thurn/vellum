// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrounge for Eternity {2}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice an artifact or creature.
//! Return target creature or Spacecraft card with mana value 5 or less from your graveyard to the
//! battlefield. Then create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice this token:
//! Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::LANDER;

pub static CARD: CardDef = Printed::ScroungeForEternity
    .additional_cost(&[CostPart::sacrifice(Filter::Types(
        Types::ARTIFACT.union(Types::CREATURE),
    ))])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::AnyOf(&[creature(), Filter::Subtype(Subtype::Spacecraft)]),
            mana_value_at_most(5),
            yours(),
        ])))
        .effect(&sequence(&[
            return_to_battlefield(target()),
            create_tokens(you(), &LANDER, 1),
        ]))])
    .card()
    .creating(&[&LANDER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The creature is sacrificed as the cost, after the target is chosen.
        Scenario::new("sacrificing a creature returns another and makes a Lander")
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Prop::Vanilla])
            .hand(P0, &[Card::ScroungeForEternity])
            .graveyard(P0, &[Prop::Flier])
            .actions(&[
                ME.casts(Card::ScroungeForEternity),
                Resolve,
                ME.controls(Prop::Flier, 1),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.controls(crate::tokens::LANDER_TOKEN, 1),
            ]),
    ];
}
