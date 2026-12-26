// Generated from the card store by `just card header`: notes go below the end marker.
//! Emergency Powers {5}{W}{U}
//! Instant
//!
//! Each player shuffles their hand and graveyard into their library, then draws seven cards. Exile
//! Emergency Powers.
//! Addendum — If you cast this spell during your main phase, you may put a permanent card with mana
//! value 7 or less from your hand onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ADDENDUM: Condition = Condition::AsCast(&Condition::During {
    turn: Some(Players::You),
    point: TurnPoint::Phase(TurnPhase::Main),
});

pub static CARD: CardDef = Printed::EmergencyPowers
    .abilities(&[Ability::spell().effect(&sequence(&[
        shuffle_into(
            each_player(),
            Objects::CardsIn {
                players: &each_player(),
                zones: &[Zone::Hand, Zone::Graveyard],
            },
        ),
        draw(each_player(), 7),
        exile(this()),
        if_then(
            ADDENDUM,
            &sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &Players::You,
                        Filter::All(&[
                            Filter::Types(Types::PERMANENT),
                            mana_value_at_most(7),
                        ]),
                    ),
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
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Stop])])
    .flavor_words(&[FlavorWord::last(0, "Addendum")])
    .card();
