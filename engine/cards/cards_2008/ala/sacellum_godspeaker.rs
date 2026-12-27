// Generated from the card store by `just card header`: notes go below the end marker.
//! Sacellum Godspeaker {2}{G}
//! Creature — Elf Druid, 2/2
//!
//! {T}: Reveal any number of creature cards with power 5 or greater from your hand. Add {G} for
//! each card revealed this way.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BIG_CREATURE: Filter = Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(5)]);

const REVEAL_COST: Cost =
    Cost::of_parts(&[CostPart::TAP, CostPart::reveal_any_number(BIG_CREATURE)]);

pub static CARD: CardDef = Printed::SacellumGodspeaker
    .abilities(&[Ability::mana_of(
        REVEAL_COST,
        &[Term::counted(
            ManaColor::Green,
            Amount::Times(1, &Amount::Count(&Objects::Paid(CostAction::Reveal))),
        )],
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GODSPEAKER: &str = Card::SacellumGodspeaker;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("revealing a creature card with power 5 or greater adds green mana")
                .battlefield(P0, &[GODSPEAKER, Card::Forest])
                .hand(P0, &[Card::CrawWurm, Prop::GreenCreature])
                .actions(&[
                    ME.activates(GODSPEAKER, 0),
                    ME.picks_up_to(Card::CrawWurm),
                    ME.casts(Prop::GreenCreature),
                    Resolve,
                    ME.controls(Prop::GreenCreature, 1),
                ]),
        ];
}
