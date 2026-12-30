//! Neighbours of instructions and mana abilities that add mana.

use vellum_card::ManaGain;
use vellum_card::words::Words;
use vellum_card::{
    Ability, ActionSet, AlsoPays, Amount, BasicLandTypes, Behavior, ColorChooser, Colors, Effect,
    Face, ManaColor, ManaRestriction, ManaSet, OneColorTerms, Players, Rider, RuleChange, Term,
    TwoColorMana, ZoneSet,
};
use vellum_kernel::table::is_simple;

use super::super::super::abilities::{
    Placed, mana_ability, playable_mana, preserve, restricted_to,
};
use super::super::super::targets::{self, Scope};
use super::super::super::{Neighbours, costs, here, leak, leak_slice, operands};
use super::{Kind, player_count};

/// Change the recipient or the amount, keeping the kind of mana and any spending deadline.
pub(super) fn neighbours(effect: &Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    match *effect {
        Effect::Mana(ManaGain::TwoColors(mana)) => two_colors(mana, add),
        Effect::Mana(ManaGain::OfKind {
            player,
            kind,
            amount,
            spent_only,
        }) => player_count(
            player,
            amount,
            |player, amount| {
                Effect::Mana(ManaGain::OfKind {
                    player,
                    kind,
                    amount,
                    spent_only,
                })
            },
            add,
        ),
        Effect::Mana(ManaGain::Kept {
            player,
            color,
            amount,
            until,
        }) => {
            player_count(
                player,
                amount,
                |player, amount| {
                    Effect::Mana(ManaGain::Kept {
                        player,
                        color,
                        amount,
                        until,
                    })
                },
                add,
            );
            // Mana kept until end of turn, lost as combat ends instead.
            if until == vellum_card::Duration::EndOfTurn {
                let mutant = Effect::Mana(ManaGain::Kept {
                    player,
                    color,
                    amount,
                    until: vellum_card::Duration::EndOfCombat,
                });
                add(
                    Kind::ModifyDuration,
                    "until end of combat".to_owned(),
                    mutant,
                );
            }
        }
        Effect::Mana(ManaGain::KeptRestricted { .. }) => kept_restricted(effect, add),
        Effect::Mana(ManaGain::OfOneColor {
            player,
            amount,
            terms,
        }) => one_color(player, amount, terms, add),
        Effect::Mana(ManaGain::InAnyCombination {
            player,
            amount,
            colors,
        }) => {
            player_count(
                player,
                amount,
                |player, amount| {
                    Effect::Mana(ManaGain::InAnyCombination {
                        player,
                        amount,
                        colors,
                    })
                },
                add,
            );
            let all = Colors(0b1_1111);
            if colors != all {
                let changed = Effect::Mana(ManaGain::InAnyCombination {
                    player,
                    amount,
                    colors: all,
                });
                add(Kind::ManaProduct, "of any color".to_owned(), changed);
            }
        }
        Effect::Mana(ManaGain::InAnyCombinationOf(mana)) => in_colors_of(mana, add),
        Effect::Mana(ManaGain::KeptInColors(mana)) => kept_in_colors(mana, add),
        Effect::Mana(ManaGain::RestrictedCombination { .. }) => restricted_combination(effect, add),
        Effect::Mana(ManaGain::KeptRestrictedCombination { .. }) => {
            kept_restricted_combination(effect, add);
        }
        _ => unreachable!("only instructions that add an amount of mana"),
    }
}

fn two_colors(mana: &TwoColorMana, add: &mut impl FnMut(Kind, String, Effect)) {
    let with = |changed| Effect::Mana(ManaGain::TwoColors(leak(changed)));
    let more = TwoColorMana {
        second: mana.second + 1,
        ..*mana
    };
    add(Kind::Amount, "one more of the other".to_owned(), with(more));
    if mana.spent_only.is_some() {
        let free = TwoColorMana {
            spent_only: None,
            ..*mana
        };
        add(Kind::ManaProduct, "unrestricted".to_owned(), with(free));
    }
}

/// Neighbours of restricted mana in any combination of colors: another player or number, and
/// mana spent on anything.
fn restricted_combination(effect: &Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let &Effect::Mana(ManaGain::RestrictedCombination {
        player,
        amount,
        restriction,
    }) = effect
    else {
        unreachable!("only restricted mana in any combination of colors");
    };
    player_count(
        player,
        amount,
        |player, amount| {
            Effect::Mana(ManaGain::RestrictedCombination {
                player,
                amount,
                restriction,
            })
        },
        add,
    );
    let free = Effect::Mana(ManaGain::InAnyCombination {
        player,
        amount,
        colors: Colors(0b1_1111),
    });
    add(Kind::ManaProduct, "spent on anything".to_owned(), free);
}

/// Neighbours of restricted mana in any combination of colors that is kept: another player or
/// number, another restriction, and mana that is only restricted or only kept.
fn kept_restricted_combination(effect: &Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let &Effect::Mana(ManaGain::KeptRestrictedCombination {
        player,
        amount,
        restriction,
    }) = effect
    else {
        unreachable!("only kept and restricted mana in any combination of colors");
    };
    let build = |player, amount, restriction| {
        Effect::Mana(ManaGain::KeptRestrictedCombination {
            player,
            amount,
            restriction,
        })
    };
    player_count(
        player,
        amount,
        |player, amount| build(player, amount, restriction),
        add,
    );
    let accepts = |next| super::super::accepted(build(player, amount, next));
    for (name, next) in restrictions(restriction, &accepts) {
        add(Kind::ManaProduct, name, build(player, amount, next));
    }
    let free = Effect::Mana(ManaGain::KeptInColors(vellum_card::KeptManaInColors {
        player,
        amount,
        colors: Colors::ALL,
        until: vellum_card::Duration::EndOfTurn,
    }));
    add(Kind::ManaProduct, "spent on anything".to_owned(), free);
    let lost = Effect::Mana(ManaGain::RestrictedCombination {
        player,
        amount,
        restriction,
    });
    add(
        Kind::ModifyDuration,
        "lost as the step ends".to_owned(),
        lost,
    );
}

/// Neighbours of mana in an object's colors: another player or number, and any color.
fn in_colors_of(mana: vellum_card::ManaInColorsOf, add: &mut impl FnMut(Kind, String, Effect)) {
    player_count(
        mana.player,
        mana.count,
        |player, count| {
            Effect::Mana(ManaGain::InAnyCombinationOf(vellum_card::ManaInColorsOf {
                player,
                count,
                ..mana
            }))
        },
        add,
    );
    let any = Effect::Mana(ManaGain::InAnyCombination {
        player: mana.player,
        amount: mana.count,
        colors: Colors(0b1_1111),
    });
    add(Kind::ManaProduct, "of any color".to_owned(), any);
}

/// Neighbours of kept mana in any combination of some colors: another player or number, any color,
/// mana that is lost as combat ends, and mana that is not kept at all.
fn kept_in_colors(mana: vellum_card::KeptManaInColors, add: &mut impl FnMut(Kind, String, Effect)) {
    let with = |changed| Effect::Mana(ManaGain::KeptInColors(changed));
    player_count(
        mana.player,
        mana.amount,
        |player, amount| {
            with(vellum_card::KeptManaInColors {
                player,
                amount,
                ..mana
            })
        },
        add,
    );
    if mana.colors != Colors::ALL {
        let any = vellum_card::KeptManaInColors {
            colors: Colors::ALL,
            ..mana
        };
        add(Kind::ManaProduct, "of any color".to_owned(), with(any));
    }
    if mana.until == vellum_card::Duration::EndOfTurn {
        let shorter = vellum_card::KeptManaInColors {
            until: vellum_card::Duration::EndOfCombat,
            ..mana
        };
        let name = "until end of combat".to_owned();
        add(Kind::ModifyDuration, name, with(shorter));
    }
    let lost = Effect::Mana(ManaGain::InAnyCombination {
        player: mana.player,
        amount: mana.amount,
        colors: mana.colors,
    });
    let name = "lost as the step ends".to_owned();
    add(Kind::ModifyDuration, name, lost);
}

/// Neighbours of restricted mana that is kept: who adds it and how much, what it may be spent on,
/// and mana that is only restricted or only kept.
fn kept_restricted(effect: &Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let Effect::Mana(ManaGain::KeptRestricted {
        player,
        color,
        amount,
        until,
        spent_only,
    }) = *effect
    else {
        return;
    };
    let build = |player, amount, spent_only| {
        Effect::Mana(ManaGain::KeptRestricted {
            player,
            color,
            amount,
            until,
            spent_only,
        })
    };
    player_count(
        player,
        amount,
        |player, amount| build(player, amount, spent_only),
        add,
    );
    let accepts = |next| super::super::accepted(build(player, amount, next));
    for (name, next) in restrictions(spent_only, &accepts) {
        add(Kind::ManaProduct, name, build(player, amount, next));
    }
    let freely = Effect::Mana(ManaGain::Kept {
        player,
        color,
        amount,
        until,
    });
    add(Kind::ManaProduct, "spent on anything".to_owned(), freely);
    let lost = Effect::Mana(ManaGain::OfKind {
        player,
        kind: color,
        amount,
        spent_only: Some(spent_only),
    });
    add(
        Kind::ModifyDuration,
        "lost as the step ends".to_owned(),
        lost,
    );
}

/// Neighbours of mana of one color: who adds it and how much, who chooses the color where that
/// is not the one player who adds it, and what it may be spent on.
fn one_color(
    player: Players,
    amount: Amount,
    terms: OneColorTerms,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let build = |player, amount, terms| {
        Effect::Mana(ManaGain::OfOneColor {
            player,
            amount,
            terms,
        })
    };
    player_count(
        player,
        amount,
        |player, amount| build(player, amount, terms),
        add,
    );
    if player != Players::You {
        let (name, chooser) = match terms.chooser {
            ColorChooser::Recipient => ("you choose the color", ColorChooser::You),
            ColorChooser::You => ("the recipient chooses the color", ColorChooser::Recipient),
        };
        let changed = build(player, amount, OneColorTerms { chooser, ..terms });
        add(Kind::ManaProduct, name.to_owned(), changed);
    }
    // Each color in turn left out of "{U}, {R}, or {W}".
    if terms.colors != Colors::ALL {
        for color in Colors::EACH {
            if terms.colors.contains(color) && terms.colors != color {
                let colors = terms.colors.minus(color);
                let changed = build(player, amount, terms.among(colors));
                add(Kind::ManaProduct, format!("no {color:?}"), changed);
            }
        }
    }
    if let Some(until) = terms.kept {
        let with = |kept| build(player, amount, OneColorTerms { kept, ..terms });
        let lost = "lost as the step ends".to_owned();
        add(Kind::ModifyDuration, lost, with(None));
        // Mana kept until end of turn, lost as combat ends instead.
        if until == vellum_card::Duration::EndOfTurn {
            let shorter = with(Some(vellum_card::Duration::EndOfCombat));
            add(
                Kind::ModifyDuration,
                "until end of combat".to_owned(),
                shorter,
            );
        }
    }
    if let Some(restriction) = terms.spent_only {
        let with = |spent_only| {
            build(
                player,
                amount,
                OneColorTerms {
                    spent_only,
                    ..terms
                },
            )
        };
        let accepts = |next| super::super::accepted(with(Some(next)));
        for (name, next) in restrictions(restriction, &accepts) {
            add(Kind::ManaProduct, name, with(Some(next)));
        }
        add(
            Kind::ManaProduct,
            "spent on anything".to_owned(),
            with(None),
        );
    }
}

/// Neighbours of a mana ability's product: colour swaps (which never stand in for a count) and
/// amount changes on each term (retaining colour and counting only valid mutants).
pub(in super::super::super) fn ability_products(
    ability: &Ability,
    siblings: &[Ability],
    face: Option<&Face>,
    valid: &Placed,
) -> Neighbours<Ability> {
    // A mana ability's body always adds its mana to its controller (`Players::You`); its
    // constructors (`Ability::mana`, `Ability::mana_of`, `Ability::mana_then`) allow no other
    // recipient. Record exact single-occurrence coverage for that player node.
    if let Behavior::Data(
        Effect::Mana(ManaGain::Choice { player, .. } | ManaGain::Product { player })
        | Effect::Sequence(
            [
                Effect::Mana(ManaGain::Choice { player, .. } | ManaGain::Product { player }),
                ..,
            ],
        ),
    ) = ability.body()
    {
        operands::fixed_player(*player);
    }
    let product = ability.produces();
    if product == ManaSet::NONE {
        let mut out = term_amounts(ability, valid);
        // One mana of any of the exiled cards' colors, where the ability makes one of each.
        if ability.product() == Term::EACH_EXILED_COLOR
            && let Some(changed) = with_terms(ability, &[Term::colors_of_exiled_with_this()])
            && valid(changed).is_ok()
        {
            out.push(("one of the exiled colors".to_owned(), changed));
        }
        spend_and_control(ability, valid, &mut out);
        return out;
    }
    let native = face.map_or(0, |face| {
        BasicLandTypes::of(face.subtypes.read(&Words::NONE))
            .mana()
            .intrinsic_mana()
    });
    let other_simple = siblings
        .iter()
        .filter(|other| !std::ptr::eq(*other, ability) && is_simple(other))
        .fold(native, |colors, other| colors | other.produces().colors);
    let mut out = Vec::new();
    // Swap one colour bit for another; this is a colour change, not an amount site.
    if let Some(from) = ManaColor::ALL
        .into_iter()
        .find(|&color| product.includes(color))
        && let Some(to) = ManaColor::ALL.into_iter().find(|&color| {
            let bit = ManaSet::one(color).colors;
            (bit & product.colors) == 0 && (!is_simple(ability) || (bit & other_simple) == 0)
        })
    {
        let colors = (product.colors & !ManaSet::one(from).colors) | ManaSet::one(to).colors;
        let changed = mana_ability(
            ability,
            *ability.cost(),
            ManaSet { colors, ..product },
            ability.after_mana(),
        );
        if playable_mana(&changed, face.is_none()) && valid(changed).is_ok() {
            out.push((format!("{from:?} to {to:?}"), changed));
        }
    }
    let mut amount_mutants = Vec::new();
    for amount in costs::unsigned(product.amount).filter(|n| (1..=3).contains(n)) {
        // A ManaSet chooses once for the whole amount. Changing the amount
        // must not also let the controller split that choice between colors.
        let changed = mana_ability(
            ability,
            *ability.cost(),
            ManaSet { amount, ..product },
            ability.after_mana(),
        );
        if playable_mana(&changed, face.is_none()) && valid(changed).is_ok() {
            amount_mutants.push((format!("amount {amount}"), changed));
        }
    }
    out.extend(here(
        "Amount",
        &Amount::Fixed(product.amount),
        amount_mutants,
    ));
    spend_and_control(ability, valid, &mut out);
    out
}

/// Neighbours of a mana ability's `if_you_control` filter and `spent_only` spending
/// restriction (its cast filter, any filter on the sources of abilities it pays for, and any rider's players).
fn spend_and_control(ability: &Ability, valid: &Placed, out: &mut Neighbours<Ability>) {
    if let Some(filter) = ability.only_if_you_control() {
        let found = targets::filters_matching(*filter, Scope::Battlefield, &|f| {
            valid(ability.if_you_control(leak(f))).is_ok()
        });
        for (name, f) in found {
            out.push((
                format!("if you control {name}"),
                ability.if_you_control(leak(f)),
            ));
        }
    }
    if let Some(restriction) = ability.spend() {
        let accepts = |next| valid(ability.spent_only(next)).is_ok();
        for (name, next) in restrictions(restriction, &accepts) {
            out.push((name, ability.spent_only(next)));
        }
    }
}

/// Neighbours of what some mana may be spent on: its cast filter, the zones a spell is cast from,
/// any filter on the sources of abilities it pays for, its rider dropped, the players of a rider
/// that changes a rule, and the spells whose casting with it triggers an ability.
fn restrictions(
    restriction: &'static ManaRestriction,
    accepts: &dyn Fn(&'static ManaRestriction) -> bool,
) -> Neighbours<&'static ManaRestriction> {
    let mut out = Vec::new();
    let with_cast = |cast| {
        leak(ManaRestriction {
            cast,
            ..*restriction
        })
    };
    let cast_found = targets::filters_matching(restriction.cast, Scope::Stack, &|cast| {
        accepts(with_cast(cast))
    });
    for (name, cast) in cast_found {
        out.push((format!("spend cast {name}"), with_cast(cast)));
    }
    if restriction.from != ZoneSet::ALL {
        for (name, from) in [("any zone", ZoneSet::ALL), ("hand", ZoneSet::HAND)] {
            let next = leak(ManaRestriction {
                from,
                ..*restriction
            });
            if from != restriction.from && accepts(next) {
                out.push((format!("spend on spells from {name}"), next));
            }
        }
    }
    other_uses(restriction, &mut out);
    if let Some(filter) = restriction.also.ability_sources() {
        let with_sources = |f| {
            let also = match restriction.also {
                AlsoPays::AbilitiesOfSources(_) => AlsoPays::AbilitiesOfSources(leak(f)),
                AlsoPays::AbilitiesOrColorlessCost(_) => {
                    AlsoPays::AbilitiesOrColorlessCost(leak(f))
                }
                _ => AlsoPays::AbilitiesOf(leak(f)),
            };
            leak(ManaRestriction {
                also,
                ..*restriction
            })
        };
        let also_found =
            targets::filters_matching(*filter, Scope::Battlefield, &|f| accepts(with_sources(f)));
        for (name, f) in also_found {
            out.push((format!("spend abilities {name}"), with_sources(f)));
        }
    }
    if restriction.rider.is_some() {
        let next = leak(ManaRestriction {
            rider: None,
            ..*restriction
        });
        if accepts(next) {
            out.push(("spend with no rider".to_owned(), next));
        }
    }
    if let Some(Rider::Rule(rider)) = restriction.rider {
        let with_rider = |players| {
            leak(ManaRestriction {
                rider: Some(Rider::Rule(leak(RuleChange { players, ..*rider }))),
                ..*restriction
            })
        };
        let players_found =
            operands::chooser_matching(rider.players, &|players| accepts(with_rider(players)));
        for (name, players) in players_found {
            out.push((format!("spend rider {name}"), with_rider(players)));
        }
    }
    rider_spells(restriction, accepts, &mut out);
    out
}

/// Neighbours of the spells that a rider is about, for one that has an ability of the face trigger.
fn rider_spells(
    restriction: &'static ManaRestriction,
    accepts: &dyn Fn(&'static ManaRestriction) -> bool,
    out: &mut Neighbours<&'static ManaRestriction>,
) {
    let (spells, name, rider): (_, _, &dyn Fn(vellum_card::Filter) -> Rider) =
        match restriction.rider {
            Some(Rider::TriggersThisTurn { spells, ability }) => {
                (spells, "when spent on", &move |spells| {
                    Rider::TriggersThisTurn { spells, ability }
                })
            }
            Some(Rider::OfferExileOnResolution { spells, ability }) => {
                (spells, "offers exile of", &move |spells| {
                    Rider::OfferExileOnResolution { spells, ability }
                })
            }
            Some(Rider::WheneverCast { spells, ability }) => {
                (spells, "whenever cast", &move |spells| {
                    Rider::WheneverCast { spells, ability }
                })
            }
            _ => return,
        };
    let with_spells = |spells| {
        leak(ManaRestriction {
            rider: Some(rider(spells)),
            ..*restriction
        })
    };
    let found =
        targets::filters_matching(spells, Scope::Stack, &|spells| accepts(with_spells(spells)));
    for (changed, spells) in found {
        out.push((format!("{name} {changed}"), with_spells(spells)));
    }
}

/// Neighbours of what some mana may be spent on beside spells: without equip abilities, Class
/// levels, cumulative upkeep, the last card exiled or costs with {X}, without special actions, for generic mana too, and for each special
/// action alone.
fn other_uses(
    restriction: &'static ManaRestriction,
    out: &mut Neighbours<&'static ManaRestriction>,
) {
    let without = |also| {
        leak(ManaRestriction {
            also,
            ..*restriction
        })
    };
    for (also, costs) in [
        (AlsoPays::EquipAbilities, "equip abilities"),
        (AlsoPays::PowerUp, "power-up abilities"),
        (AlsoPays::ClassLevel, "Class levels"),
        (AlsoPays::CostsWithX, "costs with X"),
        (AlsoPays::CumulativeUpkeep, "cumulative upkeep"),
        (AlsoPays::LastExiledWithThis, "the last card exiled"),
    ] {
        if restriction.also == also {
            out.push((format!("not for {costs}"), without(AlsoPays::Nothing)));
        }
    }
    if let AlsoPays::AbilitiesOrColorlessCost(filter) = restriction.also {
        out.push((
            "not for costs with C".to_owned(),
            without(AlsoPays::AbilitiesOf(filter)),
        ));
        out.push((
            "not for abilities or costs with C".to_owned(),
            without(AlsoPays::Nothing),
        ));
    }
    if restriction.also == AlsoPays::EverythingButGeneric {
        out.push((
            "for generic costs too".to_owned(),
            without(AlsoPays::Everything),
        ));
    }
    if let AlsoPays::SpecialActions(actions) = restriction.also {
        out.push((
            "not for special actions".to_owned(),
            without(AlsoPays::Nothing),
        ));
        // Each one action alone, where the mana pays for both or for the other.
        for (action, name) in [
            (ActionSet::UNLOCK_DOOR, "unlocking doors"),
            (ActionSet::TURN_FACE_UP, "turning permanents face up"),
            (
                ActionSet::TURN_CREATURE_FACE_UP,
                "turning creatures face up",
            ),
            (ActionSet::FORETELL, "foretelling"),
            (ActionSet::MORPH_COST, "paying morph costs"),
            (
                ActionSet::MANIFEST_MANA_COST,
                "paying manifested creatures' mana costs",
            ),
        ] {
            if actions != action {
                out.push((
                    format!("for {name} alone"),
                    without(AlsoPays::SpecialActions(action)),
                ));
            }
        }
    }
}

/// Neighbours of each term's amount in an [`Ability::mana_of`] product.
fn term_amounts(ability: &Ability, valid: &Placed) -> Neighbours<Ability> {
    let terms = ability.product();
    let mut out = Vec::new();
    for (index, &term) in terms.iter().enumerate() {
        let candidates: Neighbours<Amount> = match term.amount {
            Amount::Fixed(n) => costs::unsigned(n)
                .filter(|&v| v >= 1)
                .map(|v| (format!("amount {v}"), Amount::Fixed(v)))
                .collect(),
            other => operands::other_amounts(other),
        };
        let mut valid_mutants = Vec::new();
        for (name, amount) in candidates {
            let mut next = terms.to_vec();
            next[index].amount = amount;
            if let Some(changed) = with_terms(ability, &next)
                && valid(changed).is_ok()
            {
                let label = if terms.len() > 1 {
                    format!("term {index} {name}")
                } else {
                    name
                };
                valid_mutants.push((label, changed));
            }
        }
        out.extend(here("Amount", &term.amount, valid_mutants));
    }
    out
}

/// Builds a mana ability with `terms`, keeping its cost, restriction and other fields.
fn with_terms(ability: &Ability, terms: &[Term]) -> Option<Ability> {
    let fixed = |term: &Term| {
        matches!(term.kinds, vellum_card::Kinds::Fixed(bits) if bits.is_power_of_two())
            && matches!(term.amount, Amount::Fixed(_))
    };
    let mut changed = match terms {
        // What it does after its mana stays as it is.
        _ if !ability.after_mana().is_empty() => match ability.body() {
            Behavior::Data(body) if terms.len() > 1 && terms.iter().all(fixed) => {
                Ability::mana_of_then(*ability.cost(), leak_slice(terms.to_vec()), body)
            }
            Behavior::Data(_) | Behavior::Custom(_) => return None,
        },
        [only] => match only.as_set() {
            Some(set) if (1..=3).contains(&set.amount) => Ability::mana(*ability.cost(), set),
            Some(_) => return None,
            None => Ability::mana_of(*ability.cost(), leak_slice(terms.to_vec())),
        },
        _ => Ability::mana_of(*ability.cost(), leak_slice(terms.to_vec())),
    };
    if let Some(filter) = ability.only_if_you_control() {
        changed = restricted_to(changed, filter);
    }
    if let Some(restriction) = ability.spend() {
        changed = changed.spent_only(restriction);
    }
    Some(preserve(ability, changed))
}
