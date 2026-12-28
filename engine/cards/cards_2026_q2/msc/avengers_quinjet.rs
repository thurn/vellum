// Generated from the card store by `just card header`: notes go below the end marker.
//! Avengers Quinjet {5}
//! Artifact — Vehicle, 4/4
//!
//! Flying
//! Whenever this Vehicle enters or attacks, choose one —
//! • You may put a Hero creature card from your hand onto the battlefield.
//! • Return target Hero creature card from your graveyard to your hand.
//! Crew 3
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ENTERS_OR_ATTACKS: Trigger = Trigger::ENTERS.also(&Trigger::ATTACKS);

static HERO_CARD: Filter = Filter::All(&[creature(), Filter::Subtype(Subtype::Hero)]);

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(
        &sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &Players::You, HERO_CARD),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                objects: those(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ]),
        &[],
    ),
    Mode::new(
        &return_to_hand(target()),
        &[TargetSpec::graveyard_card(Filter::All(&[
            creature(),
            Filter::Subtype(Subtype::Hero),
            Filter::Whose(&Players::You),
        ]))],
    ),
]);

pub static CARD: CardDef = Printed::AvengersQuinjet
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&ENTERS_OR_ATTACKS).choosing(&MODAL),
        Ability::crew(3),
    ])
    .card();
