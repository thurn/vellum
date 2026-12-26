// Generated from the card store by `just card header`: notes go below the end marker.
//! Foreboding Statue {3}
//! Artifact Creature — Construct, 1/2
//!
//! {T}: Add one mana of any color. Put an omen counter on this creature.
//! At the beginning of your end step, if there are three or more omen counters on this creature,
//! untap it, then transform it.
//!
//! Forsaken Thresher
//! Artifact Creature — Construct, 5/5
//!
//! At the beginning of your first main phase, add one mana of any color.
// End of the generated card header.
// Provisional (unread a260af3ed3ec, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ForebodingStatue,
    PrintedShape::ForebodingStatue,
    &[
        Printed::ForebodingStatue
            .abilities(&[
                Ability::mana_then(
                    Cost::TAP,
                    &sequence(&[
                        add_mana(you(), ManaSet::any_color(1)),
                        add_counters(this(), CounterKind::Omen, 1),
                    ]),
                ),
                Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                    .only_if(&Condition::Compare(
                        Amount::Counters(Objects::This, CounterKind::Omen),
                        Comparison::AtLeast,
                        Amount::Fixed(3),
                    ))
                    .effect(&sequence(&[Effect::Untap(this()), transform(this())])),
            ])
            .wordings(&[Wording::of(1)
                .joined(&[Join::Then])
                .refers(&[(1, Reference::It), (2, Reference::It)])]),
        Printed::ForsakenThresher.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::PrecombatMain,
            Players::You,
        ))
        .effect(&add_mana_of_one_color(you(), Amount::Fixed(1)))]),
    ],
);
