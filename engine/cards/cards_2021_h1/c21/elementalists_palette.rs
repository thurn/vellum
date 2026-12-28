// Generated from the card store by `just card header`: notes go below the end marker.
//! Elementalist's Palette {3}
//! Artifact
//!
//! Whenever you cast a spell with {X} in its mana cost, put two charge counters on this artifact.
//! {T}: Add one mana of any color.
//! {T}: Add {C} for each charge counter on this artifact. Spend this mana only on costs that
//! contain {X}.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static COSTS_WITH_X: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[]),
    from: ZoneSet::ALL,
    also: AlsoPays::CostsWithX,
    rider: None,
};

pub static CARD: CardDef = Printed::ElementalistsPalette
    .abilities(&[
        Ability::triggered(&const { Trigger::casts(Players::You, Filter::ManaCostHasX) })
            .effect(&add_counters(this(), CounterKind::Charge, 2)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::mana_of(
            Cost::of_parts(&[CostPart::TAP]),
            &[Term::counted(
                ManaColor::Colorless,
                Amount::Counters(Objects::This, CounterKind::Charge),
            )],
        )
        .spent_only(&COSTS_WITH_X),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It), (1, Reference::Name)])])
    .card();
