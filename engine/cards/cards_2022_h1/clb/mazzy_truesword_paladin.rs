// Generated from the card store by `just card header`: notes go below the end marker.
//! Mazzy, Truesword Paladin {1}{R}{G}{W}
//! Legendary Creature — Halfling Knight, 3/4
//!
//! Whenever an enchanted creature attacks one of your opponents, it gets +2/+0 and gains trample
//! until end of turn.
//! Whenever an Aura you control is put into your graveyard from the battlefield, exile it. Until
//! the end of your next turn, you may cast that card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static ENCHANTED_ATTACKS: Trigger = Trigger::of(
    TriggerEvent::Attacks,
    Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Enchanted { ours: false },
    ])),
)
.attacking(Players::EachOpponent);

/// The graveyard is yours, so the Aura is one that you own as well as control.
static AURA_DIES: Trigger = Trigger::of(
    TriggerEvent::PutIntoGraveyard {
        from: Some(Zone::Battlefield),
    },
    Subject::A(Filter::All(&[Filter::Subtype(Subtype::Aura), yours()])),
)
.whose(Players::You);

pub static CARD: CardDef = Printed::MazzyTrueswordPaladin
    .abilities(&[
        Ability::triggered(&ENCHANTED_ATTACKS).effect(&modify(
            that_card(),
            &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&AURA_DIES).effect(&sequence(&[
            exile(that_card_from_your_graveyard()),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN,
            ),
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(0, Reference::It)]),
    ])
    .card();
