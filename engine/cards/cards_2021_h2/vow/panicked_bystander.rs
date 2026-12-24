// Generated from the card store by `just card header`: notes go below the end marker.
//! Panicked Bystander {1}{W}
//! Creature — Human Peasant, 2/2
//!
//! Whenever this creature or another creature you control dies, you gain 1 life.
//! At the beginning of your end step, if you gained 3 or more life this turn, transform this
//! creature.
//!
//! Cackling Culprit
//! Creature — Human Rogue, 3/5
//!
//! Whenever this creature or another creature you control dies, you gain 1 life.
//! {1}{B}: This creature gains deathtouch until end of turn.
// End of the generated card header.
// Phase draft 9929efa1efda: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);
const TRIGGER_100: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = card_with_shape(
    Card::PanickedBystander,
    PrintedShape::PanickedBystander,
    &[
        Printed::PanickedBystander.abilities(&[
            Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1)),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
                .only_if(&Condition::Compare(
                    Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                    Comparison::AtLeast,
                    Amount::Fixed(3),
                ))
                .effect(&transform(this())),
        ]),
        Printed::CacklingCulprit.abilities(&[
            Ability::triggered(&TRIGGER_100).effect(&gain_life(you(), 1)),
            Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&modify(
                this(),
                &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                Duration::EndOfTurn,
            )),
        ]),
    ],
);
