// Generated from the card store by `just card header`: notes go below the end marker.
//! Hostile Hostel
//! Land
//!
//! {T}: Add {C}.
//! {1}, {T}, Sacrifice a creature: Put a soul counter on this land. Then if there are three or more
//! soul counters on it, remove those counters, transform it, then untap it. Activate only as a
//! sorcery.
//!
//! Creeping Inn
//! Artifact Creature — Horror Construct, 3/7
//!
//! Whenever this creature attacks, you may exile a creature card from your graveyard. If you do,
//! each opponent loses X life and you gain X life, where X is the number of creature cards exiled
//! with this creature.
//! {4}: This creature phases out.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_DEAD_CREATURES: Objects = cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::Types(Types::CREATURE),
);

static EXILED_WITH: Objects = matching(&Objects::ExiledWithThis, Filter::Types(Types::CREATURE));

pub static CARD: CardDef = card_with_shape(
    Card::HostileHostel,
    PrintedShape::HostileHostel,
    &[
        Printed::HostileHostel.abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
            Ability::activated(Cost::of(
                mana("{1}"),
                &[
                    CostPart::TAP,
                    CostPart::sacrifice(Filter::Types(Types::CREATURE)),
                ],
            ))
            .as_a_sorcery()
            .effect(&sequence(&[
                add_counters(this(), CounterKind::Soul, 1),
                if_then(
                    Condition::Compare(
                        Amount::Counters(Objects::This, CounterKind::Soul),
                        Comparison::AtLeast,
                        Amount::Fixed(3),
                    ),
                    &sequence(&[
                        Effect::Counters(CounterEffect::RemoveCounters {
                            objects: Objects::This,
                            kind: Some(CounterKind::Soul),
                            count: Amount::Counters(Objects::This, CounterKind::Soul),
                            up_to: false,
                        }),
                        transform(this()),
                        Effect::Untap(this()),
                    ]),
                ),
            ])),
        ]),
        Printed::CreepingInn.abilities(&[
            Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
                may_choose(
                    you(),
                    YOUR_DEAD_CREATURES,
                    Prompt::new(Purpose::Choose).most(1),
                ),
                exile_linked(those()),
                if_then(
                    Condition::Did,
                    &sequence(&[
                        Effect::LoseLife {
                            player: Players::EachOpponent,
                            amount: Amount::Count(&EXILED_WITH),
                        },
                        Effect::GainLife {
                            player: Players::You,
                            amount: Amount::Count(&EXILED_WITH),
                        },
                    ]),
                ),
            ])),
            Ability::activated(Cost::mana(mana("{4}"))).effect(&phase_out(this())),
        ]),
    ],
);
