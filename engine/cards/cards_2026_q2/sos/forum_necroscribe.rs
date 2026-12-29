// Generated from the card store by `just card header`: notes go below the end marker.
//! Forum Necroscribe {5}{B}
//! Creature — Troll Warlock, 5/4
//!
//! Ward—Discard a card.
//! Repartee — Whenever you cast an instant or sorcery spell that targets a creature, return target
//! creature card from your graveyard to the battlefield.
// End of the generated card header.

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
