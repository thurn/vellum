// Generated from the card store by `just card header`: notes go below the end marker.
//! Ojer Pakpatiq, Deepest Epoch {2}{U}{U}
//! Legendary Creature — God, 4/3
//!
//! Flying
//! Whenever you cast an instant spell from your hand, it gains rebound. (Exile it as it resolves.
//! At the beginning of your next upkeep, you may cast it from exile without paying its mana cost.)
//! When Ojer Pakpatiq dies, return it to the battlefield tapped and transformed under its owner's
//! control with three time counters on it.
//!
//! Temple of Cyclical Time
//! Land
//!
//! (Transforms from Ojer Pakpatiq, Deepest Epoch.)
//! {T}: Add {U}. Remove a time counter from this land.
//! {2}{U}, {T}: Transform this land. Activate only if it has no time counters on it and only as a
//! sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NO_TIME_COUNTERS: Condition = Condition::Compare(
    Amount::Counters(Objects::This, CounterKind::Time),
    Comparison::Equal,
    Amount::Fixed(0),
);

pub static CARD: CardDef = card_with_shape(
    Card::OjerPakpatiqDeepestEpoch,
    PrintedShape::OjerPakpatiqDeepestEpoch,
    &[
        Printed::OjerPakpatiqDeepestEpoch
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::triggered(&Trigger::casts_from(
                    Players::You,
                    Filter::Types(Types::INSTANT),
                    Zone::Hand,
                ))
                .effect(&Effect::OnStack(StackEffect::GainsRebound(
                    Objects::TriggeredOn,
                ))),
                Ability::triggered(&Trigger::DIES).effect(&return_transformed_tapped_with(
                    this_card_in_graveyard(),
                    CounterKind::Time,
                    3,
                )),
            ]),
        Printed::TempleOfCyclicalTime.abilities(&[
            Ability::mana_then(
                Cost::TAP,
                &sequence(&[
                    add_mana(you(), ManaSet::one(ManaColor::Blue)),
                    remove_counters(this(), CounterKind::Time, 1),
                ]),
            ),
            Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::TAP]))
                .only_if(&NO_TIME_COUNTERS)
                .as_a_sorcery()
                .effect(&transform(this())),
        ]),
    ],
);
