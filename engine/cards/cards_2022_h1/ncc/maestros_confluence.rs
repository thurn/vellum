// Generated from the card store by `just card header`: notes go below the end marker.
//! Maestros Confluence {3}{U}{B}{R}
//! Sorcery
//!
//! Choose three. You may choose the same mode more than once.
//! • Return target monocolored instant or sorcery card from your graveyard to your hand.
//! • Target creature gets -3/-3 until end of turn.
//! • Goad each creature target player controls. (Until your next turn, those creatures attack each
//! combat if able and attack a player other than you if able.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MONOCOLORED_SPELL_CARD: Filter = Filter::AnyOf(&[
    Filter::All(&[
        Filter::Types(Types::INSTANT),
        Filter::ColorCount(1),
        Filter::Whose(&Players::You),
    ]),
    Filter::All(&[
        Filter::Types(Types::SORCERY),
        Filter::ColorCount(1),
        Filter::Whose(&Players::You),
    ]),
]);

const THEIR_CREATURES: Objects = permanents_controlled_by(&target_player(), creature());

pub static CARD: CardDef = Printed::MaestrosConfluence
    .abilities(&[Ability::modal(
        &Modal::choose(
            ModeCount::exactly(3),
            &[
                Mode::new(
                    &return_to_hand(target()),
                    &[TargetSpec::one(
                        TargetKind::GraveyardCard,
                        MONOCOLORED_SPELL_CARD,
                    )],
                ),
                Mode::new(
                    &modify(
                        target(),
                        &[Modification::ModifyPt(-3, -3)],
                        Duration::EndOfTurn,
                    ),
                    &[TargetSpec::creature()],
                ),
                Mode::new(&goad(THEIR_CREATURES), &[TargetSpec::player()]),
            ],
        )
        .repeating(),
    )])
    .card();
