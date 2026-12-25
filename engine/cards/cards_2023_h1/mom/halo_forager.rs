// Generated from the card store by `just card header`: notes go below the end marker.
//! Halo Forager {1}{U}{B}
//! Creature — Faerie Rogue, 3/1
//!
//! Flying
//! When this creature enters, you may pay {X}. When you do, you may cast target instant or sorcery
//! card with mana value X from a graveyard without paying its mana cost. If that spell would be put
//! into a graveyard, exile it instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FREE_THEN_EXILED: CastTerms = CastTerms::FREE.exiled_instead();

pub static CARD: CardDef = Printed::HaloForager
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&sequence(&[
            may_pay(you(), mana("{X}")),
            reflexive_carrying(if_you_do(), 1, &Amount::ThatMany),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                instant_or_sorcery(),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::Equal,
                    StatValue::Amount(&Amount::Carried),
                ),
            ])))
            .effect(&may_cast_on(you(), target(), &FREE_THEN_EXILED)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Halo Forager casts a card whose mana value is the X that was paid")
                .hand(P0, &[Card::HaloForager])
                .graveyard(P0, &[Prop::Removal])
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                    ],
                )
                .battlefield(P1, &[Prop::Artifact])
                .actions(&[
                    ME.casts(Card::HaloForager),
                    Resolve,
                    Resolve,
                    ME.yes(),
                    ME.x(3),
                    ME.chooses(DecisionKind::CastOffer, Prop::Removal),
                    ME.has(Zone::Exile, Prop::Removal, 1),
                    THEM.has(Zone::Hand, Prop::Artifact, 1),
                ]),
        ];
}
