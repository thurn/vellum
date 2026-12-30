//! Neighbours of a permission to cast spells from the top of a library
//! ([`Governed::CastFromLibraryTop`], [`Governed::CastFromLibraryTopOnceEachTurn`],
//! [`Governed::CastFromLibraryTopWithParts`], [`Governed::CastFromLibraryTopWithHaste`]) or to plot
//! cards from there ([`Governed::PlotFromLibraryTop`]).

use vellum_card::{CostPart, Filter, Governed};

/// The permission for other spells (`filters`), and for the mana cost where it asks for life.
/// The other way round is no neighbour: a permission that says nothing of its cost names no
/// life to pay.
pub(super) fn neighbours(
    filters: Vec<(String, Filter)>,
    spells: Filter,
    pay_life: bool,
) -> Vec<(String, Governed)> {
    let mut out: Vec<_> = filters
        .into_iter()
        .map(|(name, spells)| (name, Governed::CastFromLibraryTop { spells, pay_life }))
        .collect();
    if pay_life {
        let pays_mana = Governed::CastFromLibraryTop {
            spells,
            pay_life: false,
        };
        out.push(("paying the mana cost".to_owned(), pays_mana));
    }
    out
}

/// The permission for one spell each turn: for another spell, and for any number of them.
pub(super) fn once_each_turn(
    filters: Vec<(String, Filter)>,
    spells: Filter,
) -> Vec<(String, Governed)> {
    let mut out: Vec<_> = filters
        .into_iter()
        .map(|(name, spells)| (name, Governed::CastFromLibraryTopOnceEachTurn { spells }))
        .collect();
    let any_number = Governed::CastFromLibraryTop {
        spells,
        pay_life: false,
    };
    out.push(("any number of times each turn".to_owned(), any_number));
    out
}

/// The permission for one land or spell each turn: for other cards, and for spells alone.
pub(super) fn play_once_each_turn(
    filters: Vec<(String, Filter)>,
    cards: Filter,
) -> Vec<(String, Governed)> {
    let mut out: Vec<_> = filters
        .into_iter()
        .map(|(name, cards)| (name, Governed::PlayFromLibraryTopOnceEachTurn { cards }))
        .collect();
    let spells = Governed::CastFromLibraryTopOnceEachTurn { spells: cards };
    out.push(("a spell alone".to_owned(), spells));
    out
}

/// The permission that asks for another cost: for other spells, and for no more than their own
/// costs.
pub(super) fn with_parts(
    filters: Vec<(String, Filter)>,
    spells: Filter,
    parts: &'static [CostPart],
) -> Vec<(String, Governed)> {
    let mut out: Vec<_> = filters
        .into_iter()
        .map(|(name, spells)| {
            (
                name,
                Governed::CastFromLibraryTopWithParts { spells, parts },
            )
        })
        .collect();
    let no_more = Governed::CastFromLibraryTop {
        spells,
        pay_life: false,
    };
    out.push(("for no more than their own costs".to_owned(), no_more));
    out
}

/// The permission that gives haste: for other spells, and without the haste.
pub(super) fn with_haste(
    filters: Vec<(String, Filter)>,
    spells: Filter,
) -> Vec<(String, Governed)> {
    let mut out: Vec<_> = filters
        .into_iter()
        .map(|(name, spells)| (name, Governed::CastFromLibraryTopWithHaste(spells)))
        .collect();
    let plain = Governed::CastFromLibraryTop {
        spells,
        pay_life: false,
    };
    out.push(("without haste".to_owned(), plain));
    out
}

/// The permission whose creatures enter with a counter: for other spells, with a counter of another
/// kind, and with none.
pub(super) fn with_counter(
    filters: Vec<(String, Filter)>,
    what: Governed,
) -> Vec<(String, Governed)> {
    let Governed::CastTopWithCounter { spells, counter } = what else {
        unreachable!("a permission whose creatures enter with a counter");
    };
    let mut out: Vec<_> = filters
        .into_iter()
        .map(|(name, spells)| (name, Governed::CastTopWithCounter { spells, counter }))
        .collect();
    out.extend(
        super::graveyard::counters(Some(counter))
            .into_iter()
            .map(|(name, kind)| {
                let without = Governed::CastFromLibraryTop {
                    spells,
                    pay_life: false,
                };
                let what = kind.map_or(without, |counter| Governed::CastTopWithCounter {
                    spells,
                    counter,
                });
                (name, what)
            }),
    );
    out
}

/// Casting the same cards from there instead of plotting them.
fn plot_neighbours() -> Vec<(String, Governed)> {
    vec![(
        "casting them from there instead".to_owned(),
        Governed::CastFromLibraryTop {
            spells: vellum_card::effect::build::nonland(),
            pay_life: false,
        },
    )]
}

/// The neighbours of a permission to plot from there, and of one to play the top card of an
/// opponent's library or the cards of their hand: that one with the other choice of mana, or from
/// the other zone.
pub(super) fn others(what: Governed) -> Vec<(String, Governed)> {
    if let Governed::PlayFromHandOf { opponent } = what {
        let top = Governed::PlayOpponentLibraryTop {
            opponent,
            any_color: false,
        };
        return vec![("the top of their library instead".to_owned(), top)];
    }
    let Governed::PlayOpponentLibraryTop {
        opponent,
        any_color,
    } = what
    else {
        return plot_neighbours();
    };
    let any_color = !any_color;
    let changed = Governed::PlayOpponentLibraryTop {
        opponent,
        any_color,
    };
    vec![(format!("any color {any_color}"), changed)]
}
