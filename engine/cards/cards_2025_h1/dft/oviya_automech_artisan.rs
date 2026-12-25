// Generated from the card store by `just card header`: notes go below the end marker.
//! Oviya, Automech Artisan {3}{G}
//! Legendary Creature — Human Artificer, 1/2
//!
//! Each creature that's attacking one of your opponents has trample.
//! {G}, {T}: You may put a creature or Vehicle card from your hand onto the battlefield. If you put
//! an artifact onto the battlefield this way, put two +1/+1 counters on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each creature that's attacking one of your opponents."
const ATTACKING_AN_OPPONENT: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::AttackingPlayer(&Players::EachOpponent),
]));

const CREATURE_OR_VEHICLE: Filter = Filter::AnyOf(&[
    Filter::Types(Types::CREATURE),
    Filter::Subtype(Subtype::Vehicle),
]);

pub static CARD: CardDef = Printed::OviyaAutomechArtisan
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: ATTACKING_AN_OPPONENT,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP])).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), CREATURE_OR_VEHICLE),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                objects: those(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
            // Read once the card is a permanent, which another effect may make an artifact.
            if_then(
                Condition::Is(those(), Filter::Types(Types::ARTIFACT)),
                &add_counters(those(), CounterKind::PlusOne, 2),
            ),
        ])),
    ])
    .card();
