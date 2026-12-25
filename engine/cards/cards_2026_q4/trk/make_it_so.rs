// Generated from the card store by `just card header`: notes go below the end marker.
//! Make It So {3}{U}
//! Sorcery
//!
//! Choose one —
//! • Untap target permanent you control. Target player draws two cards.
//! • Create a 1/1 red Officer creature token and draw two cards.
// End of the generated card header.
// Provisional (unread a24b30ba1f76, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Make It So
static OFFICER: CardDef = Token::OfficerToken.card();

pub static CARD: CardDef = Printed::MakeItSo
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[Effect::Untap(target()), draw(nth_target_player(1), 2)]),
            &[
                TargetSpec::one(TargetKind::Permanent, Filter::Whose(&Players::You)),
                TargetSpec::player(),
            ],
        ),
        Mode::new(
            &sequence(&[create_tokens(you(), &OFFICER, 1), draw(you(), 2)]),
            &[],
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::And])])
    .card()
    .creating(&[&OFFICER]);
