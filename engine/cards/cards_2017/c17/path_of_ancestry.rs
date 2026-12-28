// Generated from the card store by `just card header`: notes go below the end marker.
//! Path of Ancestry
//! Land
//!
//! This land enters tapped.
//! {T}: Add one mana of any color in your commander's color identity. When that mana is spent to
//! cast a creature spell that shares a creature type with your commander, scry 1. (Look at the top
//! card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ANCESTRY: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::Triggers {
        spells: Filter::All(&[
            creature(),
            Filter::SharesCreatureTypeWith(&Filter::YOUR_COMMANDER_CARD),
        ]),
        ability: AbilityIx::new(2),
    }),
};

pub static CARD: CardDef = Printed::PathOfAncestry
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::mana_of(Cost::TAP, &[Term::commander_identity(1)]).spent_only(&ANCESTRY),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&scry(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("An Elf spell shares a type with the commander in the command zone")
                .format(GameFormat::Commander)
                .interaction(&[Card::LlanowarElves, Card::ElvishMystic])
                .command_zone(P0, &[Card::ElvishMystic])
                .command_zone(P1, &[Prop::Flier])
                .battlefield(P0, &[Card::PathOfAncestry])
                .hand(P0, &[Card::LlanowarElves])
                .library(P0, &[Card::Forest, Card::Island])
                .actions(&[
                    ME.casts(Card::LlanowarElves),
                    Resolve,
                    ME.picks_up_to(Card::Forest),
                    Resolve,
                    ME.controls(Card::LlanowarElves, 1),
                ]),
        ];
}
