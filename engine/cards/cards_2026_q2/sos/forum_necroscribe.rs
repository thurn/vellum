// Generated from the card store by `just card header`: notes go below the end marker.
//! Forum Necroscribe {5}{B}
//! Creature — Troll Warlock, 5/4
//!
//! Ward—Discard a card.
//! Repartee — Whenever you cast an instant or sorcery spell that targets a creature, return target
//! creature card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::All(&[
            instant_or_sorcery(),
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::CREATURE),
                }),
                only: false,
            },
        ])
    },
);

pub static CARD: CardDef = Printed::ForumNecroscribe
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::discard(Filter::Any)])),
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_battlefield(target())),
    ])
    .flavor_words(&[FlavorWord::new(1, "Repartee")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SCRIBE: &str = Card::ForumNecroscribe;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a spell that targets an opponent's creature returns yours")
            .interaction(&[Card::Murder])
            .battlefield(P0, &[SCRIBE, Card::Swamp, Card::Swamp, Card::Swamp])
            .battlefield(P1, &[Prop::GreenCreature])
            .graveyard(P0, &[Prop::Vanilla])
            .hand(P0, &[Card::Murder])
            .actions(&[
                ME.casts(Card::Murder),
                ME.targets(Prop::GreenCreature),
                stack(2),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                stack(1),
            ]),
        Scenario::new("a spell that targets no creature does not trigger repartee")
            .interaction(&[Card::Blaze])
            .battlefield(P0, &[SCRIBE, Card::Mountain, Card::Mountain])
            .graveyard(P0, &[Prop::Vanilla])
            .hand(P0, &[Card::Blaze])
            .actions(&[
                ME.casts(Card::Blaze),
                ME.x(1),
                ME.targets_player(THEM),
                stack(1),
                Resolve,
                THEM.life(19),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
    ];
}
