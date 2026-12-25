//! Neighbours of a permission to cast the cards a permanent exiled
//! ([`Governed::CastExiledWithThis`]).

use vellum_card::Governed;

/// The permission with one of its terms the other way round. One that names no life to pay has no
/// neighbour that does, and one that asks for life has none about the mana that may be spent, as
/// it asks for the mana cost of no spell.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "the four terms of the permission, each a sentence it may say"
)]
pub(super) fn neighbours(
    flash: bool,
    any_mana: bool,
    lands: bool,
    pay_life: bool,
) -> Vec<(String, Governed)> {
    let with = |flash, any_mana, lands, pay_life| Governed::CastExiledWithThis {
        flash,
        any_mana,
        lands,
        pay_life,
    };
    let mut out = vec![
        (
            format!("flash {}", !flash),
            with(!flash, any_mana, lands, pay_life),
        ),
        (
            format!("lands {}", !lands),
            with(flash, any_mana, !lands, pay_life),
        ),
    ];
    out.push(if pay_life {
        (
            "paying the mana cost".to_owned(),
            with(flash, any_mana, lands, false),
        )
    } else {
        (
            format!("any type of mana {}", !any_mana),
            with(flash, !any_mana, lands, pay_life),
        )
    });
    out
}
