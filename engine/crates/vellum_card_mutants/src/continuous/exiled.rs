//! Neighbours of a permission to cast the cards a permanent exiled
//! ([`Governed::CastExiledWithThis`], [`Governed::CastOwnedExiledWithThis`],
//! [`Governed::PlayExiledFreeOnceOnYourTurn`], [`Governed::PlayLinkedOneSpellPerTurn`]) or to play cards from exile whatever exiled them
//! ([`Governed::PlayFromExile`], [`Governed::PlayFromExileOnceEachTurn`]). Those of a permission with
//! limits ([`Governed::LinkedCast`]) lift one limit each.

use vellum_card::{CounterKind, Filter, Governed, LinkedCast};

use super::{Neighbours, filters, graveyard};

/// The permission with one of its terms the other way round. One that names no life to pay has no
/// neighbour that does, and one that asks for life has none about the mana that may be spent, as
/// it asks for the mana cost of no spell. One that plays a card for nothing once each turn, or
/// casts one spell each turn, plays every card for its cost instead.
pub(super) fn neighbours(what: Governed) -> Vec<(String, Governed)> {
    let Governed::CastExiledWithThis {
        flash,
        any_mana,
        lands,
        pay_life,
    } = what
    else {
        return vec![(
            "every card, for its mana cost".to_owned(),
            Governed::CastExiledWithThis {
                flash: false,
                any_mana: false,
                lands: true,
                pay_life: false,
            },
        )];
    };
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

/// The permission to play exiled cards: for other cards, and for no other mana than the cost names.
pub(super) fn played(cards: Filter, any_mana: bool) -> Neighbours<Governed> {
    let mut out: Neighbours<Governed> = filters(cards)
        .into_iter()
        .map(|(name, cards)| (name, Governed::PlayFromExile { cards, any_mana }))
        .collect();
    if any_mana {
        let any_mana = false;
        out.push((
            "its own colors of mana".to_owned(),
            Governed::PlayFromExile { cards, any_mana },
        ));
    }
    out
}

/// The permission to cast exiled cards: for other cards, and for no other mana than the cost names.
pub(super) fn cast(cards: Filter, snow_as_any_color: bool) -> Neighbours<Governed> {
    let with = |cards, snow_as_any_color| Governed::CastFromExile {
        cards,
        snow_as_any_color,
    };
    let mut out: Neighbours<Governed> = filters(cards)
        .into_iter()
        .map(|(name, cards)| (name, with(cards, snow_as_any_color)))
        .collect();
    if snow_as_any_color {
        out.push(("its own colors of mana".to_owned(), with(cards, false)));
    }
    out
}

/// The permission for one card each turn: for other cards, for no other mana than the cost names,
/// and for any number of cards whoever's ability exiled them.
pub(super) fn played_once_each_turn(cards: Filter, any_color: bool) -> Neighbours<Governed> {
    let with = |cards, any_color| Governed::PlayFromExileOnceEachTurn { cards, any_color };
    let mut out: Neighbours<Governed> = filters(cards)
        .into_iter()
        .map(|(name, cards)| (name, with(cards, any_color)))
        .collect();
    if any_color {
        out.push(("its own colors of mana".to_owned(), with(cards, false)));
    }
    out.push((
        "any number of times each turn".to_owned(),
        Governed::PlayFromExile {
            cards,
            any_mana: false,
        },
    ));
    out
}

/// The permission to play cards that its controller exiled: for other cards, for other spells, and
/// for the cards whoever exiled them, with the mana their costs name.
pub(super) fn played_by_exiler(cards: Filter, spells: Filter) -> Neighbours<Governed> {
    let with = |cards, spells| Governed::PlayFromYourExile { cards, spells };
    let mut out: Neighbours<Governed> = filters(cards)
        .into_iter()
        .map(|(name, cards)| (name, with(cards, spells)))
        .collect();
    out.extend(
        filters(spells)
            .into_iter()
            .map(|(name, spells)| (format!("spells {name}"), with(cards, spells))),
    );
    out.push((
        "every card, whoever exiled it".to_owned(),
        Governed::PlayFromExile {
            cards,
            any_mana: false,
        },
    ));
    out
}

/// The neighbours of [`Governed::PlayExiledWithThis`]: its cards cast but not played as lands, and
/// paid for with the mana their costs name.
fn played_for_any_color() -> Vec<(String, Governed)> {
    let with = |any_mana, lands| Governed::CastExiledWithThis {
        flash: false,
        any_mana,
        lands,
        pay_life: false,
    };
    vec![
        ("cast only".to_owned(), with(true, false)),
        ("for its own colors".to_owned(), with(false, true)),
    ]
}

/// The neighbours of [`Governed::PlayOwnExiledWithThis`]: its controller plays every card, whoever
/// exiled it, as lands too or as spells alone.
fn played_by_its_exiler() -> Vec<(String, Governed)> {
    let with = |lands| Governed::CastExiledWithThis {
        flash: false,
        any_mana: false,
        lands,
        pay_life: false,
    };
    vec![
        ("whoever exiled them".to_owned(), with(true)),
        ("cast only".to_owned(), with(false)),
    ]
}

/// The neighbours of [`Governed::PlayExiledWithThisForLess`]: its spells cast for their whole costs,
/// or for 1 generic mana more or less than it says.
fn played_for_less(less: u8) -> Vec<(String, Governed)> {
    let whole = Governed::CastExiledWithThis {
        flash: false,
        any_mana: false,
        lands: true,
        pay_life: false,
    };
    let mut out = vec![("for their whole costs".to_owned(), whole)];
    for other in [less - 1, less + 1] {
        if (1..=5).contains(&other) {
            let what = Governed::PlayExiledWithThisForLess(other);
            out.push((format!("costing {other} less"), what));
        }
    }
    out
}

/// The neighbours of a permission to play every card exiled with the permanent
/// ([`Governed::PlayExiledWithThis`], [`Governed::PlayExiledWithThisForLess`]), or those the player exiled with it
/// ([`Governed::PlayOwnExiledWithThis`]).
pub(super) fn played_linked(what: Governed) -> Vec<(String, Governed)> {
    if let Governed::PlayOwnExiledWithThis | Governed::PlayOwnExiledThisTurn = what {
        played_by_its_exiler()
    } else if let Governed::OneForeignCastFromLinkedExile = what {
        let with = |any_mana| Governed::CastExiledWithThis {
            flash: false,
            any_mana,
            lands: false,
            pay_life: false,
        };
        vec![
            ("every card, whoever owns it".to_owned(), with(true)),
            ("for its own mana".to_owned(), with(false)),
        ]
    } else if let Governed::LinkedPlayOnOwnTurn = what {
        vec![
            (
                "every card, on any turn".to_owned(),
                Governed::PlayExiledWithThis,
            ),
            (
                "only a spell another player owns".to_owned(),
                Governed::OneForeignCastFromLinkedExile,
            ),
        ]
    } else if let Governed::PlayExiledWithThisForLess(less) = what {
        played_for_less(less)
    } else if let Governed::PlayOwnedExiledWithThis = what {
        let with = |lands| Governed::CastExiledWithThis {
            flash: false,
            any_mana: false,
            lands,
            pay_life: false,
        };
        vec![
            ("whoever owns them".to_owned(), with(true)),
            ("cast only".to_owned(), with(false)),
        ]
    } else if let Governed::CastOneExiledWithThis(_) = what {
        vec![
            (
                "any spell".to_owned(),
                Governed::CastOneExiledWithThis(Filter::Any),
            ),
            (
                "any number of spells".to_owned(),
                Governed::CastExiledWithThis {
                    flash: false,
                    any_mana: false,
                    lands: false,
                    pay_life: false,
                },
            ),
        ]
    } else if let Governed::PlayOneExiledWithThis = what {
        vec![
            (
                "any number of cards".to_owned(),
                Governed::CastExiledWithThis {
                    flash: false,
                    any_mana: false,
                    lands: true,
                    pay_life: false,
                },
            ),
            (
                "cast only".to_owned(),
                Governed::CastExiledWithThis {
                    flash: false,
                    any_mana: false,
                    lands: false,
                    pay_life: false,
                },
            ),
        ]
    } else {
        played_for_any_color()
    }
}

/// The permission with limits: for other spells, and with each limit it has lifted. A cast for
/// nothing keeps its price, since the other limits are read only of one.
pub(super) fn linked(linked: &'static LinkedCast) -> Neighbours<Governed> {
    let with = |linked: LinkedCast| Governed::LinkedCast(Box::leak(Box::new(linked)));
    let mut out: Neighbours<Governed> = filters(linked.filter)
        .into_iter()
        .map(|(name, filter)| (name, with(LinkedCast { filter, ..*linked })))
        .collect();
    let lifted = [
        (
            linked.own_only,
            "whoever owns them",
            LinkedCast {
                own_only: false,
                ..*linked
            },
        ),
        (
            linked.this_turn,
            "whenever they were exiled",
            LinkedCast {
                this_turn: false,
                ..*linked
            },
        ),
        (
            linked.max.is_some(),
            "of any mana value",
            LinkedCast {
                max: None,
                ..*linked
            },
        ),
        (
            linked.once,
            "any number of times each turn",
            LinkedCast {
                once: false,
                ..*linked
            },
        ),
        (
            !linked.extra.is_empty(),
            "for no more than their own costs",
            LinkedCast {
                extra: &[],
                ..*linked
            },
        ),
    ];
    out.extend(
        (lifted.into_iter())
            .filter(|(limited, ..)| *limited)
            .map(|(_, name, linked)| (name.to_owned(), with(linked))),
    );
    out
}
