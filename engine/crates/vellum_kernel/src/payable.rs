//! Which costs the engine has code to pay, so that a card table refuses a definition with any
//! other ([`crate::table::TableError::Cost`]). The rules' casting steps then pay every part
//! of every cost in a game, and none is skipped
//! (see [CR 601.2h](https://yawgatog.com/resources/magic-rules/#R6012h)): "The player pays the
//! total cost. ... Partial payments are not allowed. Unpayable costs can't be paid."
//!
//! The vocabulary says more than this ([`CostPart`]): a part the engine does not pay is a
//! rule not yet implemented, and a card whose cost has one cannot be played.
//!
//! Implements: none. Checks whether the engine supports the costs in a card definition.

use vellum_card::{
    Ability, AbilityKind, CardDef, Chosen, Cost, CostAction, CostPart, Measure, Removed, Zone,
    ZoneSet,
};

mod activation;
mod alternatives;
#[cfg(test)]
mod echo_tests;
mod modes;
pub(crate) mod outlets;
mod paid_object;
mod paid_power;
mod restricted_x;

use crate::table::{
    is_bare_mana_price, is_consumed, is_consumed_with_mana_price, is_energy_price, is_exert_price,
    is_hand_mana, is_life_price, is_tap_for_mana, is_tap_with_mana_price, is_untap_with_mana_price,
    removed_counter,
};
use modes::check_modes;
use outlets::is_outlet_mana;
use paid_object::{names_only, names_only_how_many};
use paid_power::{asks_only_what_it_was, counts_paid};

/// Why the engine cannot play a card for one of its costs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unpayable {
    /// A part of a cost that no code pays.
    Part(CostPart),
    /// A mana ability whose cost is outside the supported forms: mana other than {X}, life and
    /// {T}, or any of them, sacrificing or exiling its source with optional {T}, choosing the objects
    /// of an outlet ([`outlets::outlet_part`]), removing counters of one kind from its
    /// source with optional {T}, {T} and energy, {T} and exerting its source, or exiling its card from its owner's hand.
    ManaAbility,
    /// An effect or an intervening "if" names what a cost took
    /// ([`vellum_card::Objects::Paid`]) where the engine does not keep it: the engine keeps
    /// the one object of an activated ability's cost whose only chosen part takes exactly
    /// one object, with the action the effect names, or how many a part that takes any number
    /// took ([`keeps_paid_object`]). It keeps the one object a spell's additional cost chose,
    /// sacrificed, discarded, revealed from hand or exiled from a graveyard, and nothing a mana
    /// ability's or a triggered
    /// ability's cost took. Or an ability reads the mana spent to activate it where its stack entry
    /// has no room for that ([`activation::keeps_mana`]).
    Named,
    /// A face with improvise and another keyword that pays for mana with objects. The
    /// casting steps only combine delve and convoke when sharing out the total cost.
    Substitutes,
    /// A modal spell outside the limits of the casting steps and target list.
    Modes,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum CostContext {
    Spell,
    Activation,
}

/// Which printed cost parts the shared casting and activation steps can pay. Mana
/// abilities paid by their own paths are checked separately.
#[allow(clippy::too_many_lines, reason = "one pattern per kind of cost part")]
fn supports(part: &CostPart, context: CostContext) -> bool {
    match *part {
        part if activation::only_activations_pay(&part) => context == CostContext::Activation,
        CostPart::Chosen(
            CostAction::Discard,
            Chosen { zone: Zone::Hand, measure: Measure::ExactlyX, .. },
        ) => context == CostContext::Activation || *part == CostPart::discard_x(),
        CostPart::Life(_)
        // "Pay X life", with the X announced for the ability, or for the spell whose additional
        // cost it is (see CR 107.3a). No casting option asks for it ([`check`]).
        | CostPart::LifeX
        | CostPart::PayCounters(..)
        // One card in the payer's hand or permanent they control (see CR 701.4a).
        | CostPart::Behold(_)
        | CostPart::Chosen(
            CostAction::Discard,
            Chosen {
                zone: Zone::Hand,
                measure: Measure::Count(_),
                ..
            },
        )
        // A count of graveyard cards, or the X announced for the spell or ability, or collecting
        // evidence (see CR 701.59a).
        | CostPart::Chosen(
            CostAction::Exile,
            Chosen {
                zone: Zone::Graveyard,
                measure: Measure::Count(_) | Measure::ExactlyX | Measure::TotalManaValue(_),
                ..
            }
            // "Exile a creature you control": permanents, which go to exile together.
            // "Exile a nonland card from your hand".
            | Chosen { zone: Zone::Battlefield | Zone::Hand, measure: Measure::Count(_), .. },
        )
        // "Sacrifice a creature", or "Sacrifice X Squirrels", with the X announced for the ability
        // or for the spell whose additional cost it is (see CR 107.3a). [`check`] refuses a spell's
        // beside another part of its cost.
        | CostPart::Chosen(
            CostAction::Sacrifice,
            Chosen {
                zone: Zone::Battlefield,
                // Or "any number of creatures", which may be none.
                measure: Measure::Count(_) | Measure::ExactlyX | Measure::AtLeast(0),
                ..
            },
        )
        // Ninjutsu's "Return an unblocked attacking creature you control to its owner's hand"
        // is an activation's (see CR 702.49a), and beam me up's return a spell's.
        | CostPart::Chosen(
            CostAction::ReturnToHand | CostAction::BeamUp { .. },
            Chosen {
                zone: Zone::Battlefield,
                measure: Measure::Count(_),
                ..
            },
        )
        // Blight (see CR 701.68a), and "put a +1/+1 counter on a creature you control": all
        // the counters on one chosen permanent.
        | CostPart::Chosen(
            CostAction::PutCounters(..),
            Chosen {
                zone: Zone::Battlefield,
                measure: Measure::Count(1),
                ..
            },
        )
        // "Remove two +1/+1 counters from among artifacts you control" and "by removing six
        // counters from among creatures you control": one counter for each pick of a permanent
        // (see CR 118.3), or of a suspended card where the part's zone is exile.
        | CostPart::Chosen(
            CostAction::RemoveCounter(_),
            Chosen {
                zone: Zone::Battlefield | Zone::Exile,
                measure: Measure::Count(_) | Measure::ExactlyX,
                ..
            },
        )
        // "Put a card an opponent owns from exile into that player's graveyard".
        | CostPart::Chosen(
            CostAction::Process,
            Chosen {
                zone: Zone::Exile,
                measure: Measure::Count(1..),
                ..
            },
        )
        // "Exile a Fungus card from a graveyard" (any player's graveyard).
        | CostPart::Chosen(
            CostAction::ExileAny,
            Chosen {
                zone: Zone::Graveyard,
                measure: Measure::Count(1..),
                ..
            },
        )
        // Station's "Tap another untapped creature you control" and conspire's "tap two
        // untapped creatures you control" (see CR 702.78a) take a count.
        | CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                measure: Measure::Count(_),
                ..
            },
        ) => true,
        // An activation's {Q} (see CR 107.6), its mill (see CR 701.17b), "Pay X {E}" and "Discard
        // your hand": a spell's cost has none of them.
        // "Exert Basri" can always be paid (see CR 701.43b). "Reveal the creature type you chose"
        // is an activated ability's.
        // "Remove X charge counters from this artifact" and "−X" too, whose number the stack
        // entry keeps as its X.
        CostPart::This(
            CostAction::Untap
            | CostAction::Exert
            | CostAction::RevealChoice
            | CostAction::RemoveCounters(Some(_), Removed::X | Removed::AnyNumber | Removed::All),
        )
        | CostPart::LoyaltyX
        | CostPart::Mill(_)
        | CostPart::PayCountersX(_)
        | CostPart::DiscardHand
        | CostPart::RevealHand
        // "Put a card from your hand on top of your library" as an activation cost.
        | CostPart::Chosen(
            CostAction::PutOnTop,
            Chosen {
                zone: Zone::Hand,
                measure: Measure::Count(1),
                ..
            },
        )
        // "Exile one or more creature cards from your graveyard", as many as the player likes.
        | CostPart::Chosen(
            CostAction::Exile,
            Chosen {
                zone: Zone::Graveyard,
                measure: Measure::AtLeast(1..),
                ..
            }
            // "Exile one or more other artifacts you control with total mana value X".
            | Chosen {
                zone: Zone::Battlefield,
                measure: Measure::TotalManaValueX,
                ..
            }
            // "Exile an instant or sorcery spell you control".
            | Chosen {
                zone: Zone::Stack,
                measure: Measure::Count(1),
                ..
            },
        )
        // "Discard two nonland cards with the same name".
        | CostPart::Chosen(
            CostAction::Discard,
            Chosen {
                zone: Zone::Hand,
                measure: Measure::SameName(2),
                ..
            },
        )
        // "Reveal two cards from your hand that share a color".
        | CostPart::Chosen(
            CostAction::Reveal,
            Chosen {
                zone: Zone::Hand,
                measure: Measure::SharedColor(2..),
                ..
            },
        )
        // "Put three cards from your graveyard on the bottom of your library".
        | CostPart::Chosen(
            CostAction::Bottom,
            Chosen {
                zone: Zone::Graveyard,
                measure: Measure::Count(1..),
                ..
            },
        )
        // "Untap two tapped creatures you control" (see CR 701.26b).
        | CostPart::Chosen(
            CostAction::Untap,
            Chosen {
                zone: Zone::Battlefield,
                measure: Measure::Count(1..),
                ..
            },
        )
        // "Sacrifice one or more artifacts", as many as the player likes.
        | CostPart::Chosen(
            CostAction::Sacrifice,
            Chosen {
                zone: Zone::Battlefield,
                // Or "three artifact tokens with different names", or "a Swamp and a Forest".
                measure: Measure::AtLeast(1..) | Measure::DifferentNames(2..) | Measure::EachOf(_),
                ..
            },
        ) => context == CostContext::Activation,
        CostPart::This(
            CostAction::Tap
            | CostAction::Sacrifice
            | CostAction::Discard
            | CostAction::Reveal
            | CostAction::RemoveCounter(_)
            | CostAction::RemoveCounters(_, Removed::Exactly(_)),
        )
        | CostPart::Loyalty(_)
        // Craft's materials (see CR 702.167a), as many as it says, "one or more", or one of
        // each kind it names.
        | CostPart::Materials(Chosen {
            measure: Measure::Count(_) | Measure::AtLeast(1..) | Measure::EachOf(_),
            ..
        })
        | CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                measure: Measure::TotalPower(_) | Measure::ForGeneric(_) | Measure::ForGenericX
                    | Measure::ForMana | Measure::ExactlyX,
                ..
            },
        )
        // The total cost: its own mana, generic mana for an amount and any restriction on X.
        | CostPart::SpendOnlyOnX(_)
        | CostPart::ItsManaCost
        | CostPart::PaidCardManaCost
        | CostPart::GenericMana(_)
        // "Sacrifice Deconstruction Hammer", "Remove all aim counters from Hankyu": the granter.
        | CostPart::Granter(
            CostAction::Exile
            | CostAction::Tap
            | CostAction::Sacrifice
            | CostAction::Unattach
            | CostAction::RemoveCounters(Some(_), Removed::All),
        ) => context != CostContext::Spell,
        // "Choose a creature you control or a warped creature card you own in exile".
        CostPart::Choose(_)
        // Splice costs alone ask for it (see CR 702.47a).
        | CostPart::OpponentGainsLife(_)
        // "As an additional cost to cast this spell, sacrifice all creatures you control."
        | CostPart::Chosen(
            CostAction::Sacrifice,
            Chosen {
                zone: Zone::Battlefield,
                measure: Measure::All,
                ..
            },
        )
        | CostPart::ManaForOthersInGraveyard(_)
        // Harmonize's "tapping up to one untapped creature you control", which its own
        // casting step chooses and taps, and "tap any number of untapped creatures you control",
        // which may be none.
        | CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                measure: Measure::UpTo(1) | Measure::AtLeast(0),
                ..
            },
        )
        | CostPart::Chosen(
            CostAction::Exile,
            // Nethergoyf's escape: "Exile any number of other cards from your graveyard with
            // four or more card types among them".
            Chosen {
                zone: Zone::Graveyard,
                // Or evidence of the total mana value of the permanents the spell targets.
                measure: Measure::CardTypes(_) | Measure::TargetsManaValue,
                ..
            },
        )
        // "As an additional cost to cast this spell, reveal a colorless creature card from your
        // hand" (see CR 701.20a).
        | CostPart::Chosen(
            CostAction::Reveal,
            Chosen {
                zone: Zone::Hand,
                measure: Measure::Count(1),
                ..
            },
        ) => context == CostContext::Spell,
        // A spell's "waterbend {N}" or "waterbend {X}" as an additional cost, which the
        // casting steps pay as they pay a waterbend cost's taps for an activation.
        CostPart::OneOf(_) if context == CostContext::Spell && part.spell_waterbend().is_some() => {
            true
        }
        CostPart::OneOf(costs) => alternatives::one_of_supported(costs, context),
        // "Discard a card at random" as an activation cost or a spell's additional cost (see
        // CR 601.2h): paid last.
        CostPart::DiscardAtRandom(n) => n > 0,
        // "Discard X cards at random" is only a spell's additional cost (see CR 107.3a).
        CostPart::DiscardAtRandomX => context == CostContext::Spell,
        // Only an effect asks for an amount that it works out.
        CostPart::This(_)
        | CostPart::Chosen(..)
        | CostPart::LifeFor(_)
        | CostPart::GenericFor(_)
        | CostPart::PayCountersFor(..)
        | CostPart::Materials(_)
        | CostPart::Granter(_) => false,
    }
}

/// Whether `parts` has at most one choice of costs, the one the casting steps keep.
fn one_choice(parts: &[CostPart]) -> Result<(), Unpayable> {
    match parts
        .iter()
        .filter(|part| matches!(part, CostPart::OneOf(_)))
        .nth(1)
    {
        Some(part) => Err(Unpayable::Part(*part)),
        None => Ok(()),
    }
}

/// The second of `parts` that takes objects or counters, where one of them takes counters from
/// among permanents ([`CostPart::removes_counters_among`]): such a part is paid alone.
fn beside_counters_among<'a>(
    parts: impl Iterator<Item = &'a CostPart> + Clone,
) -> Option<&'a CostPart> {
    if !parts.clone().any(CostPart::removes_counters_among) {
        return None;
    }
    parts
        .filter(|part| {
            matches!(
                part,
                CostPart::Chosen(..)
                    | CostPart::OneOf(_)
                    | CostPart::This(
                        CostAction::RemoveCounter(_)
                            | CostAction::RemoveCounters(..)
                            | CostAction::PutCounters(..)
                    )
            )
        })
        .nth(1)
}

/// Whether `a` is a mana ability that a module of its own pays: one activated only as an instant,
/// of a card in a hand or a graveyard, that reveals cards, or that removes as many counters as its controller
/// says.
fn is_paid_apart(a: &Ability) -> bool {
    is_instant_mana(a)
        || crate::table::is_sorcery_mana(a)
        || is_hand_mana(a)
        || crate::table::is_graveyard_mana(a)
        || crate::table::reveal_mana(a).is_some()
        || crate::table::counted_removal(a).is_some()
}

/// Whether the mana solver, or an activation at priority, pays the whole cost of the mana ability
/// `a`: the forms that [`ability`] lists, but for those that a module of its own pays
/// ([`is_paid_apart`]).
fn is_paid_by_the_solver(a: &Ability) -> bool {
    is_tap_for_mana(a)
        || is_consumed(a)
        || is_tap_with_mana_price(a)
        || is_untap_with_mana_price(a)
        || is_bare_mana_price(a)
        || is_consumed_with_mana_price(a)
        || is_life_price(a)
        || is_energy_price(a)
        || is_exert_price(a)
        || removed_counter(a).is_some()
}

/// Whether the engine pays the cost of this ability. A mana ability is paid by the mana
/// solver, which taps its source, sacrifices or exiles it with optional {T}, pays a mana price
/// and taps it, optionally sacrificing it too, with an {X} only where it says how much mana the
/// ability adds ([`crate::table::announces_x`]), removes counters from it with optional {T}
/// ([`removed_counter`], [`crate::table::counted_removal`]), pays a mana price and untaps it
/// ([`is_untap_with_mana_price`]), pays a mana price and sacrifices or exiles it
/// ([`is_consumed_with_mana_price`]), pays a mana price alone, as often as its limit allows
/// ([`is_bare_mana_price`]), pays life with optional {T} ([`is_life_price`]), pays energy with {T}
/// ([`is_energy_price`]), exerts its source with {T} ([`is_exert_price`]), reveals cards from its controller's hand
/// ([`crate::table::reveal_mana`]), or exiles its card from its owner's hand
/// ([`is_hand_mana`]), or from its owner's graveyard for a mana price
/// ([`crate::table::is_graveyard_mana`]). It may also be activated at priority as an instant-only mana
/// ability ([`is_instant_mana`]) or an outlet ([`is_outlet_mana`]).
pub fn ability(a: &Ability) -> Result<(), Unpayable> {
    // A splice cost is paid as part of the spell spliced onto, and [`check`] reads it so.
    if is_paid_apart(a) || is_outlet_mana(a) || a.splice().is_some() {
        return Ok(());
    }
    if a.kind() == AbilityKind::Mana && !is_paid_by_the_solver(a) {
        return Err(Unpayable::ManaAbility);
    }
    let cost = a.cost();
    // "Exile this card from your graveyard", as encore says (see CR 702.141a), "Exile this card from
    // your hand", "Exile this artifact", and craft's exile of its permanent: the steps exile the card
    // of an ability that works only in a graveyard or only in a hand, or the permanent of one that
    // works on the battlefield.
    let exiles_itself = |part: &&CostPart| {
        matches!(**part, CostPart::EXILE)
            && (matches!(a.zones(), ZoneSet::GRAVEYARD | ZoneSet::HAND)
                || a.is_craft()
                || a.exiles_permanent())
    };
    // "Return this land to its owner's hand" and "Put a page counter on this artifact": only a
    // permanent goes back to a hand or gets counters.
    let acts_on_its_permanent = |part: &&CostPart| {
        matches!(
            **part,
            CostPart::RETURN_THIS | CostPart::This(CostAction::PutCounters(..))
        ) && a.zones() == ZoneSet::BATTLEFIELD
    };
    // Ward's and recover's effects ask for life equal to an amount, and ward's for its discard.
    let paid_by_effect = |part: &&CostPart| {
        matches!(part, CostPart::LifeFor(_) | CostPart::DiscardAtRandom(_))
            && (a.ward_cost().is_some() || a.is_recover())
    };
    if let Some(part) = cost.parts().iter().find(|part| {
        !(supports(part, CostContext::Activation)
            || (a.is_crew() && alternatives::crew_supported(cost))
            || activation::is_life_for_amount(a)
            || exiles_itself(part)
            || acts_on_its_permanent(part)
            || activation::bottoms_itself(a, part)
            || activation::unattaches_itself(a, part)
            || paid_by_effect(part)
            || (a.is_echo() && matches!(part, CostPart::GenericFor(_))))
    }) {
        return Err(Unpayable::Part(*part));
    }
    one_choice(cost.parts())?;
    // The sacrifice follows mana payment. A second chosen part could spend the same
    // permanent and needs joint planning before either part can be offered. A card chosen from a
    // hand or graveyard is never that permanent. A permanent the cost also sacrifices, or with
    // no mana to pay returns to its owner's hand, is only kept from being the one sacrificed. "Any
    // number of other creatures" go with the source, all at once.
    let beside_this = |part: &CostPart| {
        (matches!(cost.measure(), Some(Measure::Count(_)))
            && (*part == CostPart::SACRIFICE
                || (*part == CostPart::RETURN_THIS && cost.mana.is_zero())))
            || (*part == CostPart::SACRIFICE && cost.sacrifices_this_and_others())
    };
    if a.cost().chosen_sacrifice().is_some()
        && let Some(conflict) = a
            .cost()
            .parts()
            .iter()
            .find(|part| {
                matches!(
                    part,
                    CostPart::Chosen(action, chosen)
                        if *action != CostAction::Sacrifice && chosen.zone == Zone::Battlefield
                ) || matches!(
                    part,
                    CostPart::This(
                        CostAction::Sacrifice | CostAction::Exile | CostAction::ReturnToHand
                    )
                ) && !beside_this(part)
            })
            .or_else(|| {
                a.cost()
                    .parts()
                    .iter()
                    .filter(|part| matches!(part, CostPart::Chosen(CostAction::Sacrifice, _)))
                    .nth(1)
            })
    {
        return Err(Unpayable::Part(*conflict));
    }
    // Counters taken from among permanents are found with every counter where it is as the
    // ability is offered, so no other part may take one of those counters or permanents first.
    if let Some(conflict) = beside_counters_among(cost.parts().iter()) {
        return Err(Unpayable::Part(*conflict));
    }
    restricted_x::one_exactly_x(cost)?;
    // At most one part is paid rather than mana: the casting steps keep one count.
    let substitutes = |part: &&CostPart| matches!(part, CostPart::Chosen(_, chosen) if matches!(chosen.measure, Measure::ForGeneric(_) | Measure::ForGenericX | Measure::ForMana));
    if let Some(part) = a.cost().parts().iter().filter(substitutes).nth(1) {
        return Err(Unpayable::Part(*part));
    }
    // The most X life may be is found before the Phyrexian symbols paid with life are chosen.
    if cost.pays_x_life() && cost.mana.phyrexian() > 0 {
        return Err(Unpayable::Part(CostPart::LifeX));
    }
    // One field of the stack entry keeps the permanent that granted the ability, or the one that
    // settles its X.
    if a.takes_x_from_cost() && (a.names_granter() || cost.takes_granter()) {
        return Err(Unpayable::Named);
    }
    if let Some(part) = refused_for_mana(a, cost) {
        return Err(Unpayable::Part(part));
    }
    if a.names_paid() && !keeps_paid_object(a) {
        return Err(Unpayable::Named);
    }
    // No payment plans the mana of a player its controller chooses, which only an outlet's can be.
    if a.is_for_chosen_player() && !is_outlet_mana(a) {
        return Err(Unpayable::Named);
    }
    activation::check(a)
}

/// Whether the engine keeps what `a`'s cost took for its effect to read
/// ([`vellum_card::Objects::Paid`]): `a` is an activated ability whose cost has one chosen
/// part, which takes exactly one object (station's "Tap another untapped creature you
/// control", "Sacrifice a creature", "Exile a creature card from your graveyard") by tapping or
/// sacrificing it or exiling it from a graveyard or a hand, and every reference to what the cost took names that
/// part's action. The casting steps record that object on the ability's stack entry. It keeps a
/// card discarded from a hand too, where the effect only asks what kind of card it was, "If the
/// discarded card was a Zombie card", or its mana value.
///
/// Of a part that sacrifices any number of permanents, or exiles any number of cards from a
/// graveyard ([`Measure::AtLeast`]), it keeps only how many, with the source where the cost
/// sacrifices that too, as the entry's X, so every reference is the count of them
/// ([`vellum_card::Amount::Count`]) and the cost has no {X} of its own.
pub fn keeps_paid_object(a: &Ability) -> bool {
    if a.is_enlist() {
        return true;
    }
    if a.kind() != AbilityKind::Activated || paid_power::reads(a) {
        return false;
    }
    let mut chosen = a.cost().parts().iter().filter_map(|part| match *part {
        CostPart::Chosen(
            action,
            Chosen {
                measure: measure @ (Measure::Count(1) | Measure::AtLeast(_)),
                ..
            },
        ) => Some(Some((action, matches!(measure, Measure::AtLeast(_))))),
        CostPart::DiscardAtRandom(1) => Some(Some((CostAction::Discard, false))),
        CostPart::Chosen(..)
        | CostPart::Materials(_)
        | CostPart::Choose(_)
        | CostPart::DiscardAtRandom(_)
        | CostPart::DiscardAtRandomX => Some(None),
        CostPart::This(_)
        | CostPart::Loyalty(_)
        | CostPart::LoyaltyX
        | CostPart::Life(_)
        | CostPart::LifeFor(_)
        | CostPart::LifeX
        | CostPart::GenericFor(_)
        | CostPart::ManaForOthersInGraveyard(_)
        | CostPart::PayCounters(..)
        | CostPart::PayCountersFor(..)
        | CostPart::PayCountersX(_)
        | CostPart::OneOf(_)
        | CostPart::Mill(_)
        | CostPart::DiscardHand
        | CostPart::RevealHand
        | CostPart::SpendOnlyOnX(_)
        | CostPart::ItsManaCost
        | CostPart::OpponentGainsLife(_)
        | CostPart::PaidCardManaCost
        | CostPart::GenericMana(_)
        | CostPart::Granter(_)
        | CostPart::Behold(_) => None,
    });
    let (Some(Some((action, many))), None) = (chosen.next(), chosen.next()) else {
        return false;
    };
    if many {
        return !a.cost().announces_x() && names_only_how_many(a, action);
    }
    // A discarded card is a new object the effect could not find (see CR 400.7), but what it was
    // in the hand is kept as it leaves (`State::record_paid_card`).
    if action == CostAction::Discard {
        return names_only(a, action) && asks_only_what_it_was(a);
    }
    // A card exiled from a graveyard or a hand is recorded in exile.
    let exiles_card = a.cost().parts().iter().any(|part| {
        matches!(
            part,
            CostPart::Chosen(
                CostAction::Exile,
                Chosen {
                    zone: Zone::Graveyard | Zone::Hand,
                    ..
                }
            )
        )
    });
    if !(activation::keeps_one(action) || exiles_card) {
        return false;
    }
    names_only(a, action) && counts_paid(a) == 0
}

/// Whether the casting steps can pay for `face` with objects as its keywords say. Delve
/// can be followed by convoke, but improvise still needs a separate payment plan, and so does
/// a waterbend cost beside any of them or beside another waterbend cost.
fn substitutes(face: &vellum_card::Face) -> Result<(), Unpayable> {
    use vellum_card::Keywords;
    let k = face.keywords;
    if k.contains(Keywords::IMPROVISE) && k.intersects(Keywords::DELVE.union(Keywords::CONVOKE)) {
        return Err(Unpayable::Substitutes);
    }
    if face.waterbends() {
        let waterbends = face
            .additional_cost
            .iter()
            .filter(|part| part.spell_waterbend().is_some())
            .count()
            + face
                .casting
                .iter()
                .filter(|option| option.parts().iter().any(CostPart::is_waterbend))
                .count();
        if waterbends > 1
            || k.intersects(
                Keywords::DELVE
                    .union(Keywords::CONVOKE)
                    .union(Keywords::IMPROVISE),
            )
        {
            return Err(Unpayable::Substitutes);
        }
    }
    Ok(())
}

/// Whether `part` of `option` is the waterbend cost of an optional additional cost, "you may
/// waterbend {N}" ([`vellum_card::CastingOption::Additional`]): the option's mana is that
/// generic mana alone, and the part is its only one.
fn optional_waterbend(option: &vellum_card::CastingOption, part: &CostPart) -> bool {
    let vellum_card::CastingOption::Additional { cost, parts } = *option else {
        return false;
    };
    let colorless = cost.symbols.iter().all(|&n| n == 0) && cost.hybrid.is_empty();
    matches!(
        parts,
        [CostPart::Chosen(CostAction::Tap, Chosen { measure: Measure::ForGeneric(n), .. })]
            if *n == cost.generic && cost.x == 0 && colorless && part.is_waterbend()
    )
}

/// Whether `part` is a morph cost's "Reveal a white card in your hand", of one card. Only the
/// special action of turning a permanent face up pays it (see CR 702.37e).
fn turns_up_by_reveal(option: &vellum_card::CastingOption, part: &CostPart) -> bool {
    option.face_down_cast().is_some()
        && matches!(part, CostPart::Chosen(CostAction::Reveal, chosen)
            if chosen.zone == Zone::Hand && chosen.measure == Measure::Count(1))
}

/// The first cost of a card's faces the engine cannot pay, among the abilities each face has
/// and grants and the costs it is cast with.
pub(crate) fn check(def: &CardDef) -> Result<(), Unpayable> {
    for face in def.faces {
        substitutes(face)?;
        for a in face.abilities.iter().chain(face.grants) {
            match ability(a) {
                Err(Unpayable::Named)
                    if paid_object::keeps(face, a)
                        || paid_power::keeps(face, a)
                        || paid_power::keeps_tapped(face, a)
                        || paid_power::keeps_discarded(face, a) => {}
                paid => paid?,
            }
            if let Some(modal) = a.modes() {
                check_modes(face, a, modal)?;
            }
        }
        let options = face.casting.iter().flat_map(|option| {
            let parts = if let Some((cost, _)) = option.face_down_cast() {
                cost.parts()
            } else {
                option.parts()
            };
            parts.iter().filter(move |part| {
                !optional_waterbend(option, part) && !turns_up_by_reveal(option, part)
            })
        });
        let splices =
            (face.abilities.iter().filter_map(Ability::splice)).flat_map(|(_, cost)| cost.parts());
        if let Some(part) = face
            .additional_cost
            .iter()
            .chain(options)
            .chain(splices)
            .find(|part| !supports(part, CostContext::Spell) && !restricted_x::pays(face, part))
        {
            return Err(Unpayable::Part(*part));
        }
        x_objects(face)?;
        let additional = face.additional_cost.iter();
        let with_options = (face.casting.iter())
            .map(|option| option.parts())
            .chain([&[][..]])
            .find_map(|parts| beside_counters_among(additional.clone().chain(parts)));
        if let Some(conflict) = with_options {
            return Err(Unpayable::Part(*conflict));
        }
        // The X of an additional cost is announced however the spell is cast. A casting option's
        // would be announced only with that option, which no step reads, and the most life X may
        // be is found before the Phyrexian symbols paid with life are chosen.
        let x_life = |part: &CostPart| matches!(part, CostPart::LifeX);
        let option_parts = |o: &vellum_card::CastingOption| {
            o.face_down_cast()
                .map_or(o.parts(), |(cost, _)| cost.parts())
        };
        if (face.casting.iter()).any(|o| option_parts(o).iter().any(x_life))
            || (face.additional_cost.iter().any(x_life)
                && (face.cost.phyrexian() > 0
                    || face.casting.iter().any(|o| o.cost().phyrexian() > 0)))
        {
            return Err(Unpayable::Part(CostPart::LifeX));
        }
        evidence_of_targets(face)?;
        // A choice of costs is an additional cost the face prints, not a casting option's.
        one_choice(face.additional_cost)?;
        if let Some(part) = face
            .casting
            .iter()
            .flat_map(|option| option.parts())
            .find(|part| matches!(part, CostPart::OneOf(_)))
        {
            return Err(Unpayable::Part(*part));
        }
    }
    Ok(())
}

/// Whether a part of `face` that takes the announced X of its caster's cards or
/// permanents ([`CostPart::moves_x_objects`]) is the sole non-mana part paid for the spell:
/// either the whole additional cost with no option parts beside it, or the sole part of one
/// casting option when `face` has no additional cost. X is bounded by the objects that could
/// pay that part alone, so no other part may take some of them.
fn x_objects(face: &vellum_card::Face) -> Result<(), Unpayable> {
    let moves_x = |part: &&CostPart| part.moves_x_objects();
    for option in face.casting {
        if let Some(part) = option.parts().iter().find(moves_x)
            && (option.parts().len() > 1 || !face.additional_cost.is_empty())
        {
            return Err(Unpayable::Part(*part));
        }
    }
    let mut options = face.casting.iter().flat_map(|option| option.parts());
    match face.additional_cost.iter().find(moves_x) {
        Some(part) if face.additional_cost.len() > 1 || options.next().is_some() => {
            Err(Unpayable::Part(*part))
        }
        _ => Ok(()),
    }
}

/// Whether nothing else of `face` announces an X beside evidence of its targets' mana value
/// ([`Measure::TargetsManaValue`]), which the spell keeps as its X, and only its additional cost
/// asks for it, once.
fn evidence_of_targets(face: &vellum_card::Face) -> Result<(), Unpayable> {
    let mut parts = (face.additional_cost.iter()).filter(|part| part.is_evidence_of_targets());
    let optional = (face.casting.iter())
        .flat_map(|option| option.parts())
        .find(|part| part.is_evidence_of_targets());
    let announced = face.cost.x > 0 || face.casting.iter().any(|option| option.cost().x > 0);
    match (parts.next(), parts.next(), optional) {
        (None, _, None) => Ok(()),
        (Some(_), None, None) if !announced => Ok(()),
        (Some(part), ..) | (_, _, Some(part)) => Err(Unpayable::Part(*part)),
    }
}

/// The part of an activation cost that taps a creature for each mana, where the engine can't pay
/// the rest of `cost` with it. Such a creature pays a printed symbol of generic or colored mana.
/// Its steps count neither {X}, {C}, a symbol such as {2/W} nor the mana of a choice of costs.
fn refused_for_mana(a: &Ability, cost: &Cost) -> Option<CostPart> {
    let part = cost.parts().iter().find(|part| {
        matches!(part, CostPart::Chosen(_, chosen) if matches!(chosen.measure, Measure::ForMana))
    })?;
    let refused = a.kind() == AbilityKind::Mana
        || cost.mana.x > 0
        || cost.mana.symbols[5] > 0
        || cost.mana.hybrid.has_monocolored()
        || (cost.parts().iter()).any(|part| matches!(part, CostPart::OneOf(_)));
    refused.then_some(*part)
}

/// Whether an ability is a mana ability activated only while its controller has priority
/// ([`Timing::AsInstant`](vellum_card::Timing::AsInstant)), with no mana in its cost and parts
/// the engine pays as it activates it: tapping or sacrificing its source and discarding the
/// hand, as "Discard your hand, Sacrifice this artifact: Add three mana of any one color.
/// Activate only as an instant." It makes one kind of mana, or any one color, which its
/// controller chooses as they activate it. The mana solver never activates one: priority
/// offers it as an activation of its own.
#[inline]
pub fn is_instant_mana(a: &Ability) -> bool {
    let kinds = a.produces().colors;
    a.kind() == AbilityKind::Mana
        && a.timing() == vellum_card::Timing::AsInstant
        && (kinds.is_power_of_two() || kinds == ANY_COLOR)
        && a.cost().mana.is_zero()
        && a.cost().parts().iter().all(|part| {
            matches!(
                part,
                CostPart::This(CostAction::Tap | CostAction::Sacrifice) | CostPart::DiscardHand
            )
        })
}

/// The five colors as a [`vellum_card::ManaSet`]'s bits: "any color" (no colorless).
pub const ANY_COLOR: u8 = 0b1_1111;

#[cfg(test)]
mod tests;
