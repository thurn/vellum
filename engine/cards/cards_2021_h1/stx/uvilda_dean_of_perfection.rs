// Generated from the card store by `just card header`: notes go below the end marker.
//! Uvilda, Dean of Perfection {2}{U}
//! Legendary Creature — Djinn Wizard, 2/2
//!
//! {T}: You may exile an instant or sorcery card from your hand and put three refine counters on
//! it. It gains "At the beginning of your upkeep, if this card is exiled, remove a refine counter
//! from it" and "When the last refine counter is removed from this card, if it's exiled, you may
//! cast it. It costs {4} less to cast this way."
//!
//! Nassari, Dean of Expression {3}{R}{R}
//! Legendary Creature — Efreet Shaman, 4/4
//!
//! At the beginning of your upkeep, exile the top card of each opponent's library. Until end of
//! turn, you may cast spells from among those exiled cards, and you may spend mana as though it
//! were mana of any color to cast those spells.
//! Whenever you cast a spell from exile, put a +1/+1 counter on Nassari.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::effect::gain_in_exile;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = card_with_shape(
    Card::UvildaDeanOfPerfection,
    PrintedShape::UvildaDeanOfPerfection,
    &[
        Printed::UvildaDeanOfPerfection
            .abilities(&[Ability::activated(Cost::TAP).effect(&sequence(&[
                may_choose(
                    you(),
                    cards_in(Zone::Hand, &you(), instant_or_sorcery()),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Exile, Place::None),
                ),
                if_then(
                    Condition::Did,
                    &sequence(&[
                        exile(those()),
                        add_counters(those(), CounterKind::Refine, 3),
                        Effect::Keyword(&const { gain_in_exile(those(), 0) }),
                        Effect::Keyword(&const { gain_in_exile(those(), 1) }),
                    ]),
                ),
            ]))])
            .grants(&[
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, you()))
                    .in_zones(ZoneSet::EXILE)
                    .effect(&remove_counters(this(), CounterKind::Refine, 1)),
                Ability::triggered(&Trigger::of(
                    TriggerEvent::LastCounterRemoved(CounterKind::Refine),
                    Subject::This,
                ))
                .in_zones(ZoneSet::EXILE)
                .effect(&may_cast_on(
                    you(),
                    this(),
                    &const { CastTerms::PLAIN.costing_less(4) },
                )),
            ]),
        Printed::NassariDeanOfExpression.abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, you())).effect(&sequence(&[
                exile(top_of_library(&Players::EachOpponent, 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.any_color(),
                ),
            ])),
            Ability::triggered(&Trigger::casts_from(you(), Filter::Any, Zone::Exile))
                .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        ]),
    ],
);
