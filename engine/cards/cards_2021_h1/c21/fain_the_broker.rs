// Generated from the card store by `just card header`: notes go below the end marker.
//! Fain, the Broker {2}{B}
//! Legendary Creature — Human Warlock, 3/3
//!
//! {T}, Sacrifice a creature: Put two +1/+1 counters on target creature.
//! {T}, Remove a counter from a creature you control: Create a Treasure token.
//! {T}, Sacrifice an artifact: Create a 2/1 white and black Inkling creature token with flying.
//! {3}{B}: Untap Fain.
// End of the generated card header.
// Provisional (unread 2a9e4f672414, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Fain, the Broker
use crate::tokens::TREASURE;
use vellum_card::cost::{Chosen, CostAction, Measure};
static INKLING: CardDef = Token::InklingToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::FainTheBroker
    .abilities(&[
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::CREATURE)),
        ]))
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::PlusOne, 2)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::Chosen(
                CostAction::RemoveCounter(None),
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::CREATURE),
                    other: false,
                    measure: Measure::Count(1),
                },
            ),
        ]))
        .effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
        ]))
        .effect(&create_tokens(you(), &INKLING, 1)),
        Ability::activated(Cost::mana(mana("{3}{B}"))).effect(&Effect::Untap(this())),
    ])
    .card()
    .creating(&[&TREASURE, &INKLING]);
