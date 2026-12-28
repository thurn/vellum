// Generated from the card store by `just card header`: notes go below the end marker.
//! Supper for Spiders {1}{B}
//! Instant
//!
//! Put onto the battlefield under your control all creature cards in your opponents' graveyards
//! that were put there from the battlefield this turn. They are Food artifacts with "{2}, {T},
//! Sacrifice this artifact: You gain 3 life." (They lose all other types and subtypes.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SERVED: PutOnto = PutOnto {
    changed: &[
        Modification::SetTypes(Types::ARTIFACT),
        Modification::SetSubtype(Subtype::Food),
        Modification::grant(0),
    ],
    ..onto_battlefield_under(
        cards_in(
            Zone::Graveyard,
            &Players::EachOpponent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::PutIntoGraveyardThisTurn {
                    from: Some(Zone::Battlefield),
                },
            ]),
        ),
        Players::You,
    )
};

pub static CARD: CardDef = Printed::SupperForSpiders
    .abilities(&[Ability::spell().effect(&put_onto_battlefield(&SERVED))])
    .grants(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a Bolted creature returns as a Food with the Food ability")
                .interaction(&[BOLT])
                .battlefield(
                    P0,
                    &[
                        Card::Mountain,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Forest,
                        Card::Forest,
                    ],
                )
                .hand(P0, &[BOLT, Card::SupperForSpiders])
                .battlefield(P1, &[Prop::Vanilla])
                .actions(&[
                    ME.casts(BOLT),
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    ME.casts(Card::SupperForSpiders),
                    Resolve,
                    ME.controls(Prop::Vanilla, 1),
                    ME.creature(Prop::Vanilla, false),
                    ME.has_subtype(Prop::Vanilla, Subtype::Food, true),
                    ME.has_subtype(Prop::Vanilla, Subtype::Elk, false),
                    ME.activates_granted(Prop::Vanilla, 0),
                    Resolve,
                    ME.life(23),
                    THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                ]),
        ];
}
