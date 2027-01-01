// Generated from the card store by `just card header`: notes go below the end marker.
//! Brass's Tunnel-Grinder {2}{R}
//! Legendary Artifact
//!
//! When Brass's Tunnel-Grinder enters, discard any number of cards, then draw that many cards plus
//! one.
//! At the beginning of your end step, if you descended this turn, put a bore counter on Brass's
//! Tunnel-Grinder. Then if there are three or more bore counters on it, remove those counters and
//! transform it. (You descended if a permanent card was put into your graveyard from anywhere.)
//!
//! Tecutlan, the Searing Rift
//! Legendary Land — Cave
//!
//! (Transforms from Brass's Tunnel-Grinder.)
//! {T}: Add {R}.
//! Whenever you cast a permanent spell using mana produced by Tecutlan, discover X, where X is that
//! spell's mana value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// X is the mana value of the spell whose casting triggered the ability.
const X: Amount = Amount::ManaValue(Objects::TriggeredOn);
const DISCOVER: Effect = discover(X);

const BORE_COUNTERS: Amount = Amount::Counters(Objects::This, CounterKind::Bore);

static DISCOVERS: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::WheneverCast {
        spells: Filter::Types(Types::PERMANENT),
        ability: AbilityIx::new(1),
    }),
};

pub static CARD: CardDef = card_with_shape(
    Card::BrasssTunnelGrinder,
    PrintedShape::BrasssTunnelGrinder,
    &[
        Printed::BrasssTunnelGrinder.abilities(&[
            when_enters(&sequence(&[
                discard_up_to(you(), u8::MAX),
                Effect::Draw {
                    player: you(),
                    count: Amount::Plus(1, &Amount::ThatMany),
                },
            ])),
            Ability::triggered(&Trigger::step(TurnStep::End, you()))
                .only_if(&you_descended())
                .effect(&sequence(&[
                    add_counters(this(), CounterKind::Bore, 1),
                    if_then(
                        Condition::Compare(BORE_COUNTERS, Comparison::AtLeast, Amount::Fixed(3)),
                        &sequence(&[
                            Effect::Counters(CounterEffect::RemoveCounters {
                                objects: this(),
                                kind: Some(CounterKind::Bore),
                                count: BORE_COUNTERS,
                                up_to: false,
                            }),
                            transform(this()),
                        ]),
                    ),
                ])),
        ]),
        Printed::TecutlanTheSearingRift.abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Red)).spent_only(&DISCOVERS),
            Ability::triggered(&Trigger::REFLEXIVE).effect(&DISCOVER),
        ]),
    ],
);
