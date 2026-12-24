// Generated from the card store by `just card header`: notes go below the end marker.
//! Twitching Doll {1}{G}
//! Artifact Creature — Spider Toy, 2/2
//!
//! {T}: Add one mana of any color. Put a nest counter on this creature.
//! {T}, Sacrifice this creature: Create a 2/2 green Spider creature token with reach for each
//! counter on this creature. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIDER: CardDef = Token::SpiderToken.keywords(Keywords::REACH).card();

pub static CARD: CardDef = Printed::TwitchingDoll
    .abilities(&[
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(you(), ManaSet::any_color(1)),
                add_counters(this(), CounterKind::Nest, 1),
            ]),
        ),
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&create_tokens_arriving(
                you(),
                &SPIDER,
                Amount::AllCounters(&Objects::This),
                Arrival::NONE,
            ))
            .as_a_sorcery(),
    ])
    .card()
    .creating(&[&SPIDER]);
