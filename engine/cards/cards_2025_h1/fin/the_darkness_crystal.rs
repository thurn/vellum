// Generated from the card store by `just card header`: notes go below the end marker.
//! The Darkness Crystal {2}{B}{B}
//! Legendary Artifact
//!
//! Black spells you cast cost {1} less to cast.
//! If a nontoken creature an opponent controls would die, instead exile it and you gain 2 life.
//! {4}{B}{B}, {T}: Put target creature card exiled with The Darkness Crystal onto the battlefield
//! tapped under your control with two additional +1/+1 counters on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DYING: Filter = Filter::All(&[
    creature(),
    nontoken(),
    Filter::Whose(&Players::EachOpponent),
]);

pub static CARD: CardDef = Printed::TheDarknessCrystal
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Colors(Colors::BLACK),
            SpellCost::Less(1),
        )),
        Ability::replacing(&Replacement::exiles_dying(&DYING)).effect(&gain_life(you(), 2)),
        Ability::activated(Cost::of(mana("{4}{B}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::exiled_with_this(creature()))
            .effect(&put_onto_battlefield(&PutOnto {
                tapped: true,
                counters: &[(CounterKind::PlusOne, Amount::Fixed(2))],
                ..onto_battlefield_under(target(), Players::You)
            })),
    ])
    .card();
