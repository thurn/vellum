// Generated from the card store by `just card header`: notes go below the end marker.
//! Slobad, Iron Goblin {2}{R}
//! Legendary Creature — Phyrexian Goblin Artificer, 3/3
//!
//! {T}, Sacrifice an artifact: Add an amount of {R} equal to the sacrificed artifact's mana value.
//! Spend this mana only to cast artifact spells or activate abilities of artifacts.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlobadIronGoblin
    .abilities(&[Ability::mana_of(
        Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
        ]),
        &[Term::counted(
            ManaColor::Red,
            Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)),
        )],
    )
    .spent_only(&ManaRestriction {
        cast: Filter::Types(Types::ARTIFACT),
        from: ZoneSet::ALL,
        also: AlsoPays::AbilitiesOf(&Filter::Types(Types::ARTIFACT)),
        rider: None,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Slobad hasted by Skateboard sacrifices it to pay its own equip")
                .interaction(&[Card::Skateboard])
                .battlefield(
                    P0,
                    &[
                        Card::Skateboard,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[Card::SlobadIronGoblin])
                .actions(&[
                    ME.casts(Card::SlobadIronGoblin),
                    Resolve,
                    ME.activates(Card::Skateboard, 2),
                    Resolve,
                    ME.activates(Card::Skateboard, 2),
                    Resolve,
                ]),
        ];
}
