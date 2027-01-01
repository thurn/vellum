// Generated from the card store by `just card header`: notes go below the end marker.
//! Heirloom Mirror {1}{B}
//! Artifact
//!
//! {1}, {T}, Pay 1 life, Discard a card: Draw a card, mill a card, then put a ritual counter on
//! this artifact. Then if it has three or more ritual counters on it, remove them and transform it.
//! Activate only as a sorcery.
//!
//! Inherited Fiend
//! Creature — Demon, 4/4
//!
//! Flying
//! {2}{B}: Exile target creature card from a graveyard. Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::HeirloomMirror,
    PrintedShape::HeirloomMirror,
    &[
        Printed::HeirloomMirror.abilities(&[Ability::activated(Cost::of(
            mana("{1}"),
            &[
                CostPart::TAP,
                CostPart::Life(1),
                CostPart::discard(Filter::Any),
            ],
        ))
        .as_a_sorcery()
        .effect(&sequence(&[
            draw(you(), 1),
            mill(you(), 1),
            add_counters(this(), CounterKind::Ritual, 1),
            if_then(
                Condition::Compare(
                    Amount::Counters(Objects::This, CounterKind::Ritual),
                    Comparison::AtLeast,
                    Amount::Fixed(3),
                ),
                &sequence(&[
                    Effect::Counters(CounterEffect::RemoveCounters {
                        objects: Objects::This,
                        kind: Some(CounterKind::Ritual),
                        count: Amount::Counters(Objects::This, CounterKind::Ritual),
                        up_to: false,
                    }),
                    transform(this()),
                ]),
            ),
        ]))]),
        Printed::InheritedFiend
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::activated(Cost::mana(mana("{2}{B}")))
                .target(&TargetSpec::graveyard_card(Filter::Types(Types::CREATURE)))
                .effect(&sequence(&[
                    exile(target()),
                    add_counters(this(), CounterKind::PlusOne, 1),
                ]))]),
    ],
);
