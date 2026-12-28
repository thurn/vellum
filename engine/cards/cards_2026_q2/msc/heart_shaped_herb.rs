// Generated from the card store by `just card header`: notes go below the end marker.
//! Heart-Shaped Herb {4}
//! Artifact
//!
//! If a source an opponent controls would deal damage to you, prevent 1 of that damage.
//! {2}, {T}, Sacrifice this artifact: You may sacrifice a creature. If you do, return that card to
//! the battlefield under its owner's control with three +1/+1 counters on it and you become the
//! monarch.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FROM_OPPONENTS: DamageMatch = DamageMatch {
    source: Filter::Whose(&Players::EachOpponent),
    to: Some(Recipients::Players(Players::You)),
    combat: None,
};

static RETURN_AND_CROWN: Effect = sequence(&[
    put_onto_battlefield(&PutOnto {
        objects: Objects::Sacrificed,
        under: None,
        tapped: false,
        linked: false,
        attacking: None,
        counters: &[(CounterKind::PlusOne, Amount::Fixed(3))],
        changed: &[],
        attacking_if: None,
        counters_if: None,
    }),
    become_monarch(you()),
]);

pub static CARD: CardDef = Printed::HeartShapedHerb
    .abilities(&[
        Ability::replacing(&Replacement::prevents_some_damage(&FROM_OPPONENTS, 1)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&sequence(&[
            may(you(), &sacrifice_chosen(Players::You, creature(), 1)),
            if_then(if_you_do(), &RETURN_AND_CROWN),
        ])),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);
