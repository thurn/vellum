//! Neighbours of a permission to cast the cards a permanent exiled
//! ([`Governed::CastExiledWithThis`], [`Governed::CastOwnedExiledWithThis`]).

use vellum_card::{CounterKind, Filter, Governed};

use super::{Neighbours, filters, graveyard};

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

/// The permission for some spells among the cards its controller owns: for other spells, for every
/// card whoever owns it, and with no counters, others or one more on the permanent.
pub(super) fn owned(
    spells: Filter,
    enters_with: Option<(CounterKind, u8)>,
) -> Neighbours<Governed> {
    let with = |spells, enters_with| Governed::CastOwnedExiledWithThis {
        spells,
        enters_with,
    };
    let mut out: Neighbours<Governed> = filters(spells)
        .into_iter()
        .map(|(name, spells)| (name, with(spells, enters_with)))
        .collect();
    out.push((
        "every card exiled with it".to_owned(),
        Governed::CastExiledWithThis {
            flash: false,
            any_mana: false,
            lands: false,
            pay_life: false,
        },
    ));
    let count = enters_with.map_or(1, |(_, n)| n);
    out.extend(
        graveyard::counters(enters_with.map(|(kind, _)| kind))
            .into_iter()
            .map(|(name, kind)| (name, with(spells, kind.map(|kind| (kind, count))))),
    );
    if let Some((kind, n)) = enters_with {
        out.push((
            "one more counter".to_owned(),
            with(spells, Some((kind, n + 1))),
        ));
    }
    out
}
