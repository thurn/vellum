// Generated from the card store by `just card header`: notes go below the end marker.
//! U.S.S. Farragut, Bold Explorer {6}
//! Legendary Artifact — Spacecraft, 4/4
//!
//! Landfall — Whenever a land you control enters, you may put a creature card from your hand onto
//! the battlefield. That creature gains haste. At the beginning of the next end step, put it on the
//! bottom of your library. When you do, draw a card.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery. It's an artifact creature at 7+.)
//! 7+ | Flying
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PUT_CREATURE: Effect = sequence(&[
    may_choose_hidden(
        you(),
        cards_in(Zone::Hand, &Players::You, creature()),
        Prompt::new(Purpose::Look)
            .most(1)
            .places(Place::Battlefield, Place::None),
    ),
    put_onto_battlefield(&onto_battlefield_under(those(), Players::You)),
    if_then(
        Condition::OnBattlefield(those()),
        &sequence(&[
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::Indefinite,
            ),
            delay_with(3, those()),
        ]),
    ),
]);

pub static CARD: CardDef = Printed::USSFarragutBoldExplorer
    .abilities(&[
        Ability::triggered(&Trigger::of(
            vellum_card::TriggerEvent::Enters,
            vellum_card::Subject::A(Filter::All(&[land(), yours()])),
        ))
        .landfall()
        .effect(&PUT_CREATURE),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<7>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            Modification::AddKeywords(Keywords::FLYING),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &sequence(&[
                put_into_library(carried_object(), LibraryPosition::Bottom),
                reflexive(if_you_do(), 4),
            ]),
        ),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHIP: &str = Card::USSFarragutBoldExplorer;
    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The creature goes to the bottom at the end step and you draw")
                .battlefield(P0, &[SHIP])
                .hand(P0, &[Card::Forest, Prop::Vanilla])
                .library(P0, &[Card::Island, Card::Mountain])
                .actions(&[
                    ME.plays(Card::Forest),
                    Resolve,
                    ME.picks_up_to(Prop::Vanilla),
                    ME.controls(Prop::Vanilla, 1),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    Resolve,
                    ME.controls(Prop::Vanilla, 0),
                    ME.has(Zone::Hand, Card::Island, 1),
                    ME.library_top(&[Card::Mountain, Prop::Vanilla]),
                ]),
        ];
}
