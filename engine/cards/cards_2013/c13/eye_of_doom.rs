// Generated from the card store by `just card header`: notes go below the end marker.
//! Eye of Doom {4}
//! Artifact
//!
//! When this artifact enters, each player chooses a nonland permanent and puts a doom counter on
//! it.
//! {2}, {T}, Sacrifice this artifact: Destroy each permanent with a doom counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EyeOfDoom
    .abilities(&[
        when_enters(&puts_counters_on_chosen(
            each_player(),
            Filter::Not(&Filter::Types(Types::LAND)),
            CounterKind::Doom,
            1,
        )),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&destroy(permanents(with_counter(CounterKind::Doom)))),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EYE: &str = Card::EyeOfDoom;
    const THIRD: Player = Player(P2);

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "The doom counters are put at once, two on a permanent two players chose",
            )
            .seats(3)
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp])
            .battlefield(P1, &[Prop::Vanilla])
            .battlefield(P2, &[Prop::GreenCreature])
            .hand(P0, &[EYE])
            .actions(&[
                ME.casts(EYE),
                ME.picks(Prop::Vanilla),
                THEM.picks(Prop::GreenCreature),
                // Nothing has a counter until the last player has chosen.
                THEM.counters(Prop::Vanilla, CounterKind::Doom, 0),
                THIRD.counters(Prop::GreenCreature, CounterKind::Doom, 0),
                THIRD.picks(Prop::Vanilla),
                THEM.counters(Prop::Vanilla, CounterKind::Doom, 2),
                THIRD.counters(Prop::GreenCreature, CounterKind::Doom, 1),
            ]),
        ];
}
