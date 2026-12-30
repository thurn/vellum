// Generated from the card store by `just card header`: notes go below the end marker.
//! Shelob, Dread Weaver {3}{B}
//! Legendary Creature — Spider Demon, 3/3
//!
//! Whenever a nontoken creature an opponent controls dies, exile it.
//! {2}{B}, Put a creature card exiled with Shelob into its owner's graveyard: Put two +1/+1
//! counters on Shelob. Draw a card.
//! {X}{1}{B}: Put target creature card with mana value X exiled with Shelob onto the battlefield
//! tapped under your control.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

const THEIR_CREATURE_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        creature(),
        nontoken(),
        Filter::Whose(&Players::EachOpponent),
    ])),
);

pub static CARD: CardDef = Printed::ShelobDreadWeaver
    .abilities(&[
        Ability::triggered(&THEIR_CREATURE_DIES)
            .effect(&exile_linked(that_card_from_your_graveyard())),
        Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[CostPart::matching_exiled_with_this_to_graveyard(creature())],
        ))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 2),
            draw(you(), 1),
        ])),
        Ability::activated(Cost::mana(mana("{X}{1}{B}")))
            .target(&TargetSpec::exiled_with_this(Filter::All(&[
                creature(),
                mana_value_is_x(),
            ])))
            .effect(&put_onto_battlefield(
                &const {
                    PutOnto {
                        tapped: true,
                        ..onto_battlefield_under(target(), you())
                    }
                },
            )),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::It)]),
        Wording::of(1).joined(&[Join::Stop]),
    ])
    .card();
