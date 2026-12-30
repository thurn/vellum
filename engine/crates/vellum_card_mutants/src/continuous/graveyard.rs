//! Neighbours of a permission to cast spells from a graveyard
//! ([`Governed::CastFromGraveyard`], [`Governed::CastOnceFromGraveyard`]).

use vellum_card::{
    Ability, CostPart, CounterKind, EachTurnAmong, EachTurnCast, EachTurnSays, Filter, Governed,
    GraveyardPlay, Modification, Players,
};

use super::{Kind, Neighbours, filters, leak, leak_slice};

/// The permission for other spells , for another amount of life or none, and with no
/// counter on the permanent or one of another kind.
pub(super) fn neighbours(what: Governed) -> Neighbours<Governed> {
    if let Governed::PlayOtherGraveyardsAsYours = what {
        return of_others();
    }
    let Governed::CastFromGraveyard {
        spells,
        parts,
        enters_with,
    } = what
    else {
        unreachable!("a permission to cast from a graveyard");
    };
    let with = |spells, parts, enters_with| Governed::CastFromGraveyard {
        spells,
        parts,
        enters_with,
    };
    let mut out: Neighbours<Governed> = filters(spells)
        .into_iter()
        .map(|(name, spells)| (name, with(spells, parts, enters_with)))
        .collect();
    if let [CostPart::Life(n)] = *parts {
        out.push((
            "for no more life".to_owned(),
            with(spells, &[], enters_with),
        ));
        for life in [n - 1, n + 1].into_iter().filter(|&life| life > 0) {
            let parts = leak_slice(vec![CostPart::Life(life)]);
            out.push((format!("for {life} life"), with(spells, parts, enters_with)));
        }
    }
    out.extend(
        counters(enters_with)
            .into_iter()
            .map(|(name, kind)| (name, with(spells, parts, kind))),
    );
    out
}

/// No counter in place of the one a permanent enters with, and one of another kind.
pub(super) fn counters(enters_with: Option<CounterKind>) -> Neighbours<Option<CounterKind>> {
    let Some(kind) = enters_with else {
        return Vec::new();
    };
    let other = if kind == CounterKind::Finality {
        CounterKind::Charge
    } else {
        CounterKind::Finality
    };
    vec![
        ("entering with no counter".to_owned(), None),
        (
            format!("entering with a {} counter", other.name()),
            Some(other),
        ),
    ]
}

/// The permission for one spell: for other spells, for as many as the player likes, with no
/// counter or one of another kind, and without what it changes the spell to.
pub(super) fn once(
    spells: Filter,
    enters_with: Option<CounterKind>,
    changed: &'static [Modification],
) -> Neighbours<Governed> {
    let with = |spells, enters_with, changed| Governed::CastOnceFromGraveyard {
        spells,
        enters_with,
        changed,
    };
    let mut out: Neighbours<Governed> = filters(spells)
        .into_iter()
        .map(|(name, spells)| (name, with(spells, enters_with, changed)))
        .collect();
    out.push((
        "any number of spells".to_owned(),
        Governed::CastFromGraveyard {
            spells,
            parts: &[],
            enters_with,
        },
    ));
    out.extend(
        counters(enters_with)
            .into_iter()
            .map(|(name, kind)| (name, with(spells, kind, changed))),
    );
    if !changed.is_empty() {
        out.push((
            "changed to nothing".to_owned(),
            with(spells, enters_with, &[]),
        ));
    }
    out
}

/// The permission for one spell from a named player's graveyard: for other spells, from your own
/// graveyard without the mana of any color, and from any graveyard as often as you like.
pub(super) fn once_of(player: Players, filter: Filter) -> Neighbours<Governed> {
    let mut out: Neighbours<Governed> = filters(filter)
        .into_iter()
        .map(|(name, filter)| (name, Governed::CastOnceFromGraveyardOf { player, filter }))
        .collect();
    out.push((
        "from your graveyard with its own mana".to_owned(),
        Governed::CastOnceFromGraveyard {
            spells: filter,
            enters_with: None,
            changed: &[],
        },
    ));
    out.push((
        "any number of spells from any graveyard".to_owned(),
        Governed::CastFromAnyGraveyard {
            spells: filter,
            exiled_instead: false,
        },
    ));
    out
}

/// Change the spell filter, the graveyard, or the destination of a spell cast this way.
pub(super) fn own_exiling(spells: Filter) -> Neighbours<Governed> {
    let mut out: Neighbours<Governed> = filters(spells)
        .into_iter()
        .map(|(name, filter)| (name, Governed::CastFromOwnGraveyardExiling(filter)))
        .collect();
    out.push((
        "from any graveyard".to_owned(),
        Governed::CastFromAnyGraveyard {
            spells,
            exiled_instead: true,
        },
    ));
    out.push((
        "without exiling cast spells".to_owned(),
        Governed::CastFromGraveyard {
            spells,
            parts: &[],
            enters_with: None,
        },
    ));
    out
}

/// The permission for the top card alone: for other spells, and from anywhere in the graveyard.
/// The vocabulary can't say the top card without exiling the spell.
pub(super) fn top_exiling(spells: Filter) -> Neighbours<Governed> {
    let mut out: Neighbours<Governed> = filters(spells)
        .into_iter()
        .map(|(name, filter)| (name, Governed::CastTopOfOwnGraveyardExiling(filter)))
        .collect();
    out.push((
        "from anywhere in the graveyard".to_owned(),
        Governed::CastFromOwnGraveyardExiling(spells),
    ));
    out
}

/// Change the spell filter, or drop the life-for-mana alternative cost.
pub(super) fn for_life(spells: Filter) -> Neighbours<Governed> {
    let mut out: Neighbours<Governed> = filters(spells)
        .into_iter()
        .map(|(name, filter)| (name, Governed::CastFromGraveyardForLife(filter)))
        .collect();
    out.push((
        "for normal mana cost".to_owned(),
        Governed::CastFromGraveyard {
            spells,
            parts: &[],
            enters_with: None,
        },
    ));
    out
}

/// Playing the cards of other players' graveyards as one's own: their spells alone, for their own
/// costs and with no other permission.
fn of_others() -> Neighbours<Governed> {
    vec![(
        "casting spells from any graveyard instead".to_owned(),
        Governed::CastFromAnyGraveyard {
            spells: Filter::Any,
            exiled_instead: false,
        },
    )]
}

/// The permission to cast from any graveyard: for other spells, from only your own graveyard, and
/// toggling exile-instead-of-graveyard.
pub(super) fn any_graveyard(spells: Filter, exiled_instead: bool) -> Neighbours<Governed> {
    let mut out: Neighbours<Governed> = filters(spells)
        .into_iter()
        .map(|(name, spells)| {
            (
                name,
                Governed::CastFromAnyGraveyard {
                    spells,
                    exiled_instead,
                },
            )
        })
        .collect();
    out.push((
        "only from your graveyard".to_owned(),
        Governed::CastFromGraveyard {
            spells,
            parts: &[],
            enters_with: None,
        },
    ));
    out.push((
        if exiled_instead {
            "without exiling cast spells"
        } else {
            "exiling cast spells"
        }
        .to_owned(),
        Governed::CastFromAnyGraveyard {
            spells,
            exiled_instead: !exiled_instead,
        },
    ));
    out
}

/// A permanent's permission for one spell each turn on some terms
/// ([`Ability::cast_from_graveyard_each_turn_paying`]): for other spells, for nothing more, and with
/// the spell put into the graveyard where it would be exiled.
pub(super) fn each_turn_paying(terms: &EachTurnCast) -> Vec<(&'static str, Kind, String, Ability)> {
    // One that asks and says nothing more is another ability.
    let on = |terms: EachTurnCast| {
        if terms.parts.is_empty() && !terms.exiled_instead {
            Ability::cast_from_graveyard_each_turn(leak(terms.spells))
        } else {
            Ability::cast_from_graveyard_each_turn_paying(leak(terms))
        }
    };
    let mut out: Vec<_> = filters(terms.spells)
        .into_iter()
        .map(|(name, spells)| {
            let ability = on(EachTurnCast { spells, ..*terms });
            ("graveyard cast", Kind::RuleGoverned, name, ability)
        })
        .collect();
    if !terms.parts.is_empty() {
        out.push((
            "graveyard cast",
            Kind::RuleGoverned,
            "for no more than its own costs".to_owned(),
            Ability::cast_from_graveyard_each_turn(leak(terms.spells)),
        ));
    }
    if terms.exiled_instead {
        let ability = on(EachTurnCast {
            exiled_instead: false,
            ..*terms
        });
        let name = "put into the graveyard afterwards".to_owned();
        out.push(("graveyard cast", Kind::RuleGoverned, name, ability));
    }
    out
}

/// A permanent's permission for one spell each turn that says something of the spell or of its card
/// ([`Ability::graveyard_cast_says`]): for other spells, for other cards, and saying nothing.
pub(super) fn each_turn_saying(
    spells: Filter,
    ability: &Ability,
) -> Vec<(&'static str, Kind, String, Ability)> {
    let play_or_cast = if ability.plays_among_graveyards().is_some() {
        Ability::play_from_graveyards_each_turn_among
    } else if ability.plays_one_among_graveyard().is_some() {
        Ability::play_one_from_graveyard_each_turn_among
    } else {
        Ability::cast_from_graveyard_each_turn_among
    };
    let on = |spells: &'static Filter| match ability.graveyard_cast_says() {
        EachTurnSays::Nothing => None,
        EachTurnSays::EntersWith(kind) => Some(Ability::cast_from_graveyard_each_turn_entering(
            spells, kind,
        )),
        EachTurnSays::EntersTapped => Some(Ability::cast_from_graveyard_each_turn_tapped(spells)),
        EachTurnSays::Among(cards) => {
            let among = EachTurnAmong {
                spells: *spells,
                cards: *cards,
            };
            Some(play_or_cast(leak(among)))
        }
    };
    let without = match ability.graveyard_cast_says() {
        EachTurnSays::Nothing => return Vec::new(),
        EachTurnSays::EntersWith(_) => "entering with no counter",
        EachTurnSays::EntersTapped => "entering untapped",
        EachTurnSays::Among(_) => "for any card in the graveyard",
    };
    let mut out: Vec<_> = filters(spells)
        .into_iter()
        .filter_map(|(name, spells)| {
            let ability = on(leak(spells))?;
            Some(("graveyard cast", Kind::RuleGoverned, name, ability))
        })
        .collect();
    if let EachTurnSays::Among(&Filter::All(cards)) = ability.graveyard_cast_says() {
        for left_out in 0..cards.len() {
            let mut rest = cards.to_vec();
            rest.remove(left_out);
            let ability = play_or_cast(leak(EachTurnAmong {
                spells,
                cards: Filter::All(leak_slice(rest)),
            }));
            let name = format!("for cards without {:?}", cards[left_out]);
            out.push(("graveyard cast", Kind::RuleGoverned, name, ability));
        }
    }
    if let Some(among) = ability.plays_among_graveyards() {
        out.push((
            "graveyard cast",
            Kind::RuleGoverned,
            "a spell alone, from your graveyard".to_owned(),
            Ability::cast_from_graveyard_each_turn_among(among),
        ));
    }
    if let Some(among) = ability.plays_one_among_graveyard() {
        let spell = Ability::cast_from_graveyard_each_turn_among(among);
        let both = Ability::play_from_graveyards_each_turn_among(among);
        for (name, ability) in [
            ("a spell alone", spell),
            ("a land and a spell, from any graveyard", both),
        ] {
            out.push((
                "graveyard cast",
                Kind::RuleGoverned,
                name.to_owned(),
                ability,
            ));
        }
    }
    out.push((
        "graveyard cast",
        Kind::RuleGoverned,
        without.to_owned(),
        Ability::cast_from_graveyard_each_turn(leak(spells)),
    ));
    out
}

/// A permanent's permission to play some lands or cast a spell from a graveyard each turn
/// ([`Ability::play_matching_from_graveyard_each_turn`]), for any land.
pub(super) fn any_land(play: &'static GraveyardPlay) -> (&'static str, Kind, String, Ability) {
    let ability = Ability::play_from_graveyard_each_turn(play);
    (
        "graveyard play",
        Kind::RuleGoverned,
        "any land".to_owned(),
        ability,
    )
}

/// A permanent's permission to play one card each turn from a graveyard or outside the game
/// ([`Ability::play_from_graveyard_or_outside_each_turn`]): for other spells, and from the graveyard
/// alone.
pub(super) fn from_outside_too(
    play: &'static GraveyardPlay,
) -> Vec<(&'static str, Kind, String, Ability)> {
    let mut out: Vec<_> = filters(play.spells)
        .into_iter()
        .map(|(name, spells)| {
            let play = leak(GraveyardPlay { spells, ..*play });
            let ability = Ability::play_from_graveyard_or_outside_each_turn(play);
            ("graveyard play", Kind::RuleGoverned, name, ability)
        })
        .collect();
    out.push((
        "graveyard play",
        Kind::RuleGoverned,
        "from the graveyard alone".to_owned(),
        Ability::play_from_graveyard_each_turn(play),
    ));
    out
}
