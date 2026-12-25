// Generated from the card store by `just card header`: notes go below the end marker.
//! Anzrag's Rampage {3}{R}{R}
//! Sorcery
//!
//! Destroy all artifacts you don't control, then exile the top X cards of your library, where X is
//! the number of artifacts that were put into graveyards from the battlefield this turn. You may
//! put a creature card exiled this way onto the battlefield. It gains haste. Return it to your hand
//! at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The artifacts that were put into graveyards from the battlefield this turn, those that this
/// spell destroyed among them.
static WRECKED: Amount = Amount::Tally(
    Players::EachPlayer,
    Tally::ZoneMoves(ZoneMoves::put_into_graveyard(
        &Filter::Types(Types::ARTIFACT),
        Some(Zone::Battlefield),
    )),
    Span::ThisTurn,
);

pub static CARD: CardDef = Printed::AnzragsRampage
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            destroy(permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Not(&yours()),
            ]))),
            exile(top_of_library_amount(&you(), &WRECKED)),
            may_choose(
                you(),
                matching(&those(), creature()),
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
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::Indefinite,
            ),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_hand(carried_object())),
    ])
    .card();
