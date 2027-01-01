//! What the mana solver reads of a mana ability: whether it taps for mana alone, sacrifices its
//! source, or has a price, and whether a face has another ability that tapping it would cost.
//! Also validates which mana-changing effects the game table supports.
//!
//! Implements: none. Classifies mana abilities for the mana solver.

use vellum_card::{
    Ability, AbilityKind, Behavior, CardDef, CostAction, CostPart, CounterKind, Effect, Face, Limit,
};

/// Whether a face has an ability other than those the solver taps for, which tapping it for
/// mana would cost. Abilities that work only from a hand, such as cycling, don't count, nor does a
/// mana ability that works only from a graveyard. A mana ability that does more than add mana ([`is_costly`]) counts too: its source is a class of its
/// own, never interchangeable with a source that only adds the same mana.
pub fn has_other_ability(face: &Face) -> bool {
    face.abilities.iter().any(|a| {
        matches!(a.kind(), AbilityKind::Activated | AbilityKind::Mana)
            && (!is_simple(a) || is_costly(a))
            && !a.cost().does(CostAction::Discard)
            && !is_hand_mana(a)
            && !super::is_graveyard_mana(a)
    })
}

/// Whether a mana ability does more than add its mana ([`Ability::mana_then`]), as "{T}: Add
/// {C}{C}. This land deals 2 damage to you." does: the mana solver taps its source only when
/// the other sources cannot pay.
#[inline]
pub fn is_costly(a: &Ability) -> bool {
    !a.after_mana().is_empty()
}

/// Whether an ability is a mana ability of a card in its owner's hand whose whole cost is
/// exiling that card, as "Exile this card from your hand: Add {R}." is. Its mana is one fixed
/// [`vellum_card::ManaSet`] that may be spent on anything. The mana solver counts such a card
/// in the payer's hand as a source it consumes (`vellum_rules`' `mana::hand`).
#[inline]
pub fn is_hand_mana(a: &Ability) -> bool {
    a.kind() == AbilityKind::Mana
        && a.zones() == vellum_card::ZoneSet::HAND
        && a.cost().mana.is_zero()
        && matches!(a.cost().parts(), [CostPart::This(CostAction::Exile)])
        && a.spend().is_none()
        && a.condition().is_none()
        && a.only_if_you_control().is_none()
        && !a.timing().needs_priority()
        && a.produces().colors != 0
}

/// Whether an ability is one the solver taps for: a mana ability whose whole cost is {T},
/// whose mana may be spent on anything and that needs no priority to activate. A face with an exhaust mana ability, which can be
/// activated only once, is planned in sequence instead ([`is_planned`]), which reads whether it
/// was used.
#[inline]
pub fn is_simple(a: &Ability) -> bool {
    is_tap_for_mana(a) && a.spend().is_none() && !a.timing().needs_priority()
}

/// Whether `a` taps for one unrestricted mana with kinds read from the game state.
#[inline]
pub fn has_dynamic_kinds(a: &Ability) -> bool {
    is_simple(a)
        && matches!(
            a.product(),
            [vellum_card::Term {
                kinds: vellum_card::Kinds::CouldProduce(_)
                    | vellum_card::Kinds::ColorsCouldProduce(_)
                    | vellum_card::Kinds::ColorsOfExiledWithThis
                    | vellum_card::Kinds::ColorsOfThis
                    | vellum_card::Kinds::DeckColors
                    | vellum_card::Kinds::CommanderIdentity
                    | vellum_card::Kinds::ColorsNotedInDraft(_)
                    | vellum_card::Kinds::Chosen
                    | vellum_card::Kinds::LastNoted
                    | vellum_card::Kinds::ColorsOfMatchingInGraveyard(_)
                    | vellum_card::Kinds::ColorsAmong(_)
                    | vellum_card::Kinds::IfControlsColor(_),
                amount: vellum_card::Amount::Fixed(1),
                ..
            }]
        )
}

/// Whether an ability is a mana ability whose whole cost is {T}: [`is_simple`], or one whose
/// mana is restricted, which the solver taps only for a payment the restriction accepts. Not one
/// whose controller chooses who gets the mana, which is an outlet
/// ([`crate::table::OutletCost::NoObject`]).
#[inline]
pub fn is_tap_for_mana(a: &Ability) -> bool {
    a.kind() == AbilityKind::Mana
        && a.cost().mana.is_zero()
        && matches!(a.cost().parts(), [CostPart::This(CostAction::Tap)])
        && !a.is_for_chosen_player()
        && !a.is_effect_mana()
}

/// Whether an ability is a priced mana ability: one whose cost has a mana part, as "{1}, {T}:
/// Add {W}{U}." does, a part that chooses what pays it ([`CostPart::Chosen`]) or a choice of
/// such parts, as
/// "Sacrifice an artifact: Add {C}{C}." does, a part that removes counters from its source
/// ([`removed_counter`], [`super::counted_removal`]), a part that exerts its source ([`is_exert_price`]), or a part that pays life ([`mana_life`]) or energy ([`mana_energy`]), as
/// "{T}, Pay 1 life: Add one mana of any color." does, or one whose mana goes to a player its
/// controller chooses ([`Ability::is_for_chosen_player`]). Paying such a cost may take the mana or the permanents of other
/// sources, or may be possible only as many times as the source has counters or its controller
/// has life or energy, so the plain
/// solver, which taps each source once for nothing more, plans none: they are planned in
/// sequence (see [CR 605.3a]): "A player may activate an activated mana ability whenever they
/// have priority, whenever they are casting a spell or activating an ability that requires a
/// mana payment, or whenever a rule or effect asks for a mana payment".
///
/// [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a
#[inline]
pub fn is_priced(a: &Ability) -> bool {
    a.kind() == AbilityKind::Mana
        && (!a.cost().mana.is_zero()
            || a.cost()
                .parts()
                .iter()
                .any(|part| {
                    matches!(
                        part,
                        CostPart::Chosen(..)
                            | CostPart::OneOf(_)
                            | CostPart::This(CostAction::Exert)
                    )
                })
            || a.is_for_chosen_player()
            || removed_counter(a).is_some()
            || put_counter(a).is_some()
            || super::counted_removal(a).is_some()
            || mana_life(a) != 0
            || mana_energy(a) != 0
            // A limited one of {0} ([`is_bare_mana_price`]): any other mana price is one above.
            || (a.cost().parts().is_empty() && a.limit() != Limit::None))
}

/// The life a mana ability's cost takes as it is paid, 0 for none: 1 for "{T}, Pay 1 life: Add
/// one mana of any color." Its controller can activate it only with that much life (see
/// [CR 119.4]): "If a cost or effect allows a player to pay an amount of life greater than 0, the
/// player may do so only if their life total is greater than or equal to the amount of the
/// payment."
///
/// [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194
#[inline]
pub fn mana_life(a: &Ability) -> u8 {
    if a.kind() != AbilityKind::Mana || !a.cost().pays_player_resources_or_chooses() {
        return 0;
    }
    a.cost()
        .parts()
        .iter()
        .find_map(|part| {
            if let CostPart::Life(n) = *part {
                Some(n)
            } else {
                None
            }
        })
        .unwrap_or(0)
}

/// The energy counters a mana ability's cost takes from its controller as it is paid, 0 for none:
/// 1 for "{T}, Pay {E}: Add one mana of any color." See [CR 107.14]: "To pay {E}, a player
/// removes one energy counter from themselves." They can activate it only with that many (see
/// CR 118.3).
///
/// [CR 107.14]: https://yawgatog.com/resources/magic-rules/#R10714
#[inline]
pub fn mana_energy(a: &Ability) -> u8 {
    if a.kind() != AbilityKind::Mana || !a.cost().pays_player_resources_or_chooses() {
        return 0;
    }
    a.cost()
        .parts()
        .iter()
        .find_map(|part| {
            if let CostPart::PayCounters(CounterKind::Energy, n) = *part {
                Some(n)
            } else {
                None
            }
        })
        .unwrap_or(0)
}

/// Whether a mana ability's whole cost is {T} and a payment of energy ([`mana_energy`]), as "{T},
/// Pay {E}: Add one mana of any color." says.
pub fn is_energy_price(a: &Ability) -> bool {
    mana_energy(a) != 0
        && a.cost().mana.is_zero()
        && matches!(
            a.cost().parts(),
            [CostPart::TAP, CostPart::PayCounters(..)] | [CostPart::PayCounters(..), CostPart::TAP]
        )
}

/// Whether a mana ability's whole cost is {T} and exerting its source, as "{T}, Exert this creature:
/// Add two mana of any one color." says. The source then skips its next untap step (see CR 701.43a),
/// so a payment activates it only where the other sources cannot pay. An exertion with no {T} is no
/// such cost: it can always be paid again (see CR 701.43b), so no payment would end.
pub fn is_exert_price(a: &Ability) -> bool {
    a.kind() == AbilityKind::Mana
        && a.cost().mana.is_zero()
        && matches!(
            a.cost().parts(),
            [CostPart::TAP, CostPart::EXERT] | [CostPart::EXERT, CostPart::TAP]
        )
}

/// Whether `a`'s cost has one part that pays life, beside `parts` alone.
#[cold]
#[inline(never)]
fn life_beside(a: &Ability, parts: &[CostPart]) -> bool {
    let is_life = |part: &&CostPart| matches!(part, CostPart::Life(_));
    let all = a.cost().parts();
    all.iter().filter(is_life).count() == 1 && all.iter().filter(|p| !is_life(p)).eq(parts)
}

/// Whether a mana ability's whole cost is paying life ([`mana_life`]), with an optional {T}, as
/// "{T}, Pay 1 life: Add {G}." and "Pay 3 life: Add {R}." say.
pub fn is_life_price(a: &Ability) -> bool {
    mana_life(a) != 0
        && a.cost().mana.is_zero()
        && (life_beside(a, &[CostPart::TAP]) || life_beside(a, &[]))
}

/// Whether a mana ability may be activated any number of times, as often as its price can be
/// paid: its cost is mana, life or both, with no part that uses up its source, and it has no
/// activation limit. "{1}: Add one mana of any color." is one, and so is "Pay 3 life: Add {R}."
pub fn is_unlimited(a: &Ability) -> bool {
    (is_bare_mana_price(a) || is_life_price(a))
        && !a.cost().does(CostAction::Tap)
        && a.limit() == Limit::None
}

/// The kind and number of the counters a mana ability removes from its source, for one with no
/// mana in its cost whose whole cost is removing counters of one kind from its source, with or
/// without {T}: "Remove a charge counter from this artifact: Add one mana of any color.", "{T},
/// Remove a mining counter from this land: Add one mana of any color." or Ramos, Dragon Engine's
/// "Remove five +1/+1 counters from Ramos: Add {W}{W}{U}{U}{B}{B}{R}{R}{G}{G}." Such an ability is an ordinary
/// mana ability (see [CR 605.1a]): "it doesn't require a target ..., it could add mana to a
/// player's mana pool when it resolves, it's not a loyalty ability ..., and its cost and
/// effect don't move any card to or from a library." Its source can pay its cost only
/// while it has that many counters of the kind (see [CR 118.3]): "A player can't pay a cost without
/// having the necessary resources to pay it fully." Without {T}, it can be activated as
/// often as the source has that many, within its limit.
///
/// [CR 605.1a]: https://yawgatog.com/resources/magic-rules/#R6051a
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[inline]
pub fn removed_counter(a: &Ability) -> Option<(CounterKind, u8)> {
    // The cost says at once whether it has such a part, which few have.
    let (kind, n) = a.cost().removes()?;
    let alone = match a.cost().parts() {
        [_] => true,
        [_, _] => a.cost().does(CostAction::Tap),
        _ => false,
    };
    (alone && n > 0 && a.kind() == AbilityKind::Mana && a.cost().mana.is_zero())
        .then_some((kind?, n))
}

/// The kind and number of the counters a mana ability puts on its source, for one with no mana in
/// its cost whose whole cost is putting counters of one kind on its source, with {T} or an
/// activation limit: Wall of Roots's "Put a -0/-1 counter on this creature: Add {G}. Activate
/// only once each turn." Such an ability is an ordinary mana ability (see [CR 605.1a]). Its cost
/// can be paid only while the source can have counters of that kind put on it (see [CR 118.3]).
/// Without {T}, it can be activated as often as its limit allows, including on a turn the creature
/// entered the battlefield (see [CR 302.6]).
///
/// [CR 605.1a]: https://yawgatog.com/resources/magic-rules/#R6051a
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
/// [CR 302.6]: https://yawgatog.com/resources/magic-rules/#R3026
#[inline]
pub fn put_counter(a: &Ability) -> Option<(CounterKind, u8)> {
    // The cost says at once whether it could have such a part, which few have.
    if !a.cost().acts_on_itself_otherwise() {
        return None;
    }
    if a.kind() != AbilityKind::Mana || !a.cost().mana.is_zero() {
        return None;
    }
    let (kind, n) = match a.cost().parts() {
        [CostPart::This(CostAction::PutCounters(kind, n))] if a.limit() != Limit::None => {
            (*kind, *n)
        }
        [
            CostPart::TAP,
            CostPart::This(CostAction::PutCounters(kind, n)),
        ]
        | [
            CostPart::This(CostAction::PutCounters(kind, n)),
            CostPart::TAP,
        ] => (*kind, *n),
        _ => return None,
    };
    (n > 0).then_some((kind, n))
}

/// The plain solver can choose a color for each unit independently. When several
/// units must share a choice, the sequence solver enumerates one color per activation.
#[inline]
pub(super) fn chooses_one_kind(a: &Ability) -> bool {
    let made = a.produces();
    made.amount > 1 && !made.colors.is_power_of_two()
}

/// Whether only the mana solver's path for planned sequences (`vellum_rules`' `mana::rich`)
/// plans an ability: a priced mana ability ([`is_priced`]), one whose product no one
/// [`vellum_card::ManaSet`] says and whose kinds are not read from the game
/// ([`has_dynamic_kinds`]), one that makes several mana of a single chosen kind,
/// or one with a condition ("Activate only if you control three or
/// more artifacts") or an activation limit (exhaust, once each turn), which the plan reads before it activates
/// the ability.
#[inline]
pub fn is_planned(a: &Ability) -> bool {
    // Tested apart, where it is inlined: most abilities a scan reads make no mana.
    a.kind() == AbilityKind::Mana && !a.timing().needs_priority() && plans_mana(a)
}

/// [`is_planned`] for a mana ability.
fn plans_mana(a: &Ability) -> bool {
    is_priced(a)
        || (a.produces() == vellum_card::ManaSet::NONE && !has_dynamic_kinds(a))
        || chooses_one_kind(a)
        || a.condition().is_some()
        || a.limit() != Limit::None
}

/// The most X that a payment announces for a mana ability with {X} in its cost
/// ([`announces_x`]): as many as the colored symbols of any printed cost, Progenitus's ten. At
/// priority the ability's controller may announce more.
pub const MOST_X_IN_PAYMENT: u8 = 10;

/// Whether a mana ability has {X} in its mana price and adds an amount that X says, as "{X}, {T},
/// Sacrifice this artifact: Add X mana in any combination of colors." does (see [CR 107.3a]). The mana
/// solver plans one activation for each X up to [`MOST_X_IN_PAYMENT`], and at priority its
/// controller announces it.
///
/// [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
#[inline]
pub fn announces_x(a: &Ability) -> bool {
    // Tested apart, where it is inlined: few costs have an {X}.
    a.cost().mana.x == 1 && adds_x(a)
}

fn adds_x(a: &Ability) -> bool {
    use vellum_card::Amount;
    a.kind() == AbilityKind::Mana
        && (a.product().iter()).all(|term| matches!(term.amount, Amount::Fixed(_) | Amount::X))
        && (a.product().iter()).any(|term| matches!(term.amount, Amount::X))
        && a.after_mana().is_empty()
}

/// Whether a mana ability costs a mana price, fixed but for an {X} that says what it adds
/// ([`announces_x`]), and {T}, with an optional sacrifice of
/// its source, payment of life ([`mana_life`]) or exertion of its source, as "{R}, {T}, Exert this
/// land: Add {R}{R}." says. The rich solver pays the price before tapping or sacrificing the
/// source.
pub fn is_tap_with_mana_price(a: &Ability) -> bool {
    a.kind() == AbilityKind::Mana
        && !a.cost().mana.is_zero()
        && (a.cost().mana.x == 0 || announces_x(a))
        && (matches!(
            a.cost().parts(),
            [CostPart::TAP] | [CostPart::TAP, CostPart::EXERT] | [CostPart::EXERT, CostPart::TAP]
        ) || (mana_life(a) != 0 && life_beside(a, &[CostPart::TAP]))
            || (a.cost().does(CostAction::Tap) && has_consuming_parts(a)))
}

/// Whether a mana ability costs a fixed mana price and the sacrifice or exile of its source,
/// without {T}, as "{3}, Sacrifice this creature: Add {R}{R}{R}." does. Its source
/// may be tapped, or a creature that came under its controller's control this turn. The rich
/// solver pays the price before the source goes, as it does for one with {T}
/// ([`is_tap_with_mana_price`]).
pub fn is_consumed_with_mana_price(a: &Ability) -> bool {
    a.kind() == AbilityKind::Mana
        && !a.cost().mana.is_zero()
        && a.cost().mana.x == 0
        && !a.cost().does(CostAction::Tap)
        && has_consuming_parts(a)
}

/// Whether the mana solver reads `a` from the abilities a permanent has when a continuous effect
/// grants it, apart from a plain {T} ability ([`is_simple`]): a mana price with {T}
/// ([`is_tap_with_mana_price`]) with no {X}, as a station symbol gives "{G}, {T}: Add {G} for each
/// creature you control." Its mana is unrestricted, and it does nothing more than add it: a restriction
/// and a further instruction are found through the card that prints the ability.
pub fn is_granted_with_mana_price(a: &Ability) -> bool {
    is_tap_with_mana_price(a)
        && a.cost().mana.x == 0
        && a.spend().is_none()
        && a.after_mana().is_empty()
}

/// Whether the mana solver reads `a`, a mana ability whose cost is {T} and a fixed payment of life
/// ([`is_life_price`]), from the abilities a permanent has when a continuous effect grants it:
/// "Other Caves you control have "{T}, Pay 1 life: Add one mana of any color."" Its mana is
/// unrestricted, it has no condition or limit, and it does nothing more than add the mana.
pub fn is_granted_with_life_price(a: &Ability) -> bool {
    is_life_price(a)
        && a.cost().does(CostAction::Tap)
        && a.spend().is_none()
        && a.after_mana().is_empty()
        && a.condition().is_none()
        && a.only_if_you_control().is_none()
        && a.limit() == Limit::None
}

/// Whether the mana solver reads `a`, a {T} mana ability whose mana is restricted, from the
/// abilities a permanent has when a continuous effect grants it: "Artifacts you control have
/// "{T}: Add {U}. Spend this mana only to cast a spell from anywhere other than your hand.""
/// It makes a fixed product, one mana of any of the permanent's own colors
/// ([`makes_own_color`]) or several mana whose kinds are chosen apart ([`makes_fixed_terms`]), and
/// does nothing more. A restriction to what the source chose
/// ([`vellum_card::Filter::Chosen`]) is refused, since it would be read of the permanent the
/// ability is granted to, which chose nothing.
pub fn is_restricted_grant(a: &Ability) -> bool {
    is_tap_for_mana(a)
        && (a.produces() != vellum_card::ManaSet::NONE
            || makes_own_color(a)
            || makes_fixed_terms(a))
        && a.after_mana().is_empty()
        && a.spend()
            .is_some_and(|restriction| !restriction.cast.reads_chosen())
}

/// Whether a mana ability whose instructions add its mana ([`Ability::is_effect_mana`]) costs
/// {T} alone: one a player activates by hand at priority, which no payment plans.
#[inline]
pub fn is_effect_tap_mana(a: &Ability) -> bool {
    a.is_effect_mana()
        && a.cost().mana.is_zero()
        && matches!(a.cost().parts(), [CostPart::This(CostAction::Tap)])
}

/// Whether a mana ability makes one mana of any of its source's colors, as "Add one mana of any
/// of this creature's colors." says: which kinds those are is read of the permanent that has the
/// ability, so a permanent granted it makes its own colors.
fn makes_own_color(a: &Ability) -> bool {
    matches!(
        a.product(),
        [vellum_card::Term {
            kinds: vellum_card::Kinds::ColorsOfThis,
            amount: vellum_card::Amount::Fixed(1),
            ..
        }]
    )
}

/// Whether everything a mana ability makes is a fixed amount of kinds that the ability itself
/// names, as "Add five mana in any combination of colors." says: nothing of it is read of the
/// permanent that has the ability.
fn makes_fixed_terms(a: &Ability) -> bool {
    !a.product().is_empty()
        && a.product().iter().all(|term| {
            matches!(
                (term.kinds, term.amount),
                (vellum_card::Kinds::Fixed(_), vellum_card::Amount::Fixed(_))
            )
        })
}

/// Whether the mana solver reads `a`, a mana ability that sacrifices or exiles its source
/// ([`is_consumed`]), from the abilities a permanent has when a continuous effect grants it:
/// "It's a Treasure artifact with "{T}, Sacrifice this artifact: Add one mana of any color."" or
/// "All Slivers have "Sacrifice this permanent: Add {B}{B}."" Its mana is unrestricted, it has no
/// condition or limit, and it does nothing more than add the mana.
pub fn is_granted_consumed(a: &Ability) -> bool {
    is_consumed(a)
        && a.produces() != vellum_card::ManaSet::NONE
        && a.spend().is_none()
        && a.after_mana().is_empty()
        && a.condition().is_none()
        && a.only_if_you_control().is_none()
        && a.limit() == vellum_card::Limit::None
}

/// Whether a mana ability's whole cost is a fixed mana price, with an optional payment of life
/// ([`mana_life`]), as "{1}: Add one mana of any color." says. Its source need not be untapped,
/// nor free of summoning sickness, which only {T} and {Q} ask (see [CR 302.6]): "A creature's
/// activated ability with the tap symbol or the untap symbol in its activation cost can't be
/// activated unless the creature has been under its controller's control continuously since
/// their most recent turn began." One with no activation limit may be activated as often as its
/// price can be paid ([`is_unlimited`]). The price may be {0}, as Vivi Ornitier's is (see
/// CR 118.5), only with such a limit: with none, no payment would end.
///
/// [CR 302.6]: https://yawgatog.com/resources/magic-rules/#R3026
#[inline]
pub fn is_bare_mana_price(a: &Ability) -> bool {
    a.kind() == AbilityKind::Mana
        && a.cost().mana.x == 0
        && if a.cost().parts().is_empty() {
            !a.cost().mana.is_zero() || a.limit() != Limit::None
        } else {
            !a.cost().mana.is_zero() && mana_life(a) != 0 && life_beside(a, &[])
        }
}

/// Whether a mana ability costs a fixed mana price and {Q}, as Pili-Pala's "{2}, {Q}: Add one
/// mana of any color." It can be activated only while its source is tapped (see [CR 107.6]):
/// "A permanent that's already untapped can't be untapped again to pay the cost." The rich
/// solver pays the price, then untaps the source.
///
/// [CR 107.6]: https://yawgatog.com/resources/magic-rules/#R1076
pub fn is_untap_with_mana_price(a: &Ability) -> bool {
    a.kind() == AbilityKind::Mana
        && !a.cost().mana.is_zero()
        && a.cost().mana.x == 0
        && matches!(a.cost().parts(), [CostPart::UNTAP])
}

/// Whether a mana ability's whole cost is sacrificing its source, or exiling it, with an
/// optional {T}.
/// A Treasure pays both (see [CR 111.10a]): "{T}, Sacrifice this token: Add one mana of any
/// color." So does Ether's "{T}, Exile this artifact: Add {U}." with an exile. A payment plan
/// consumes the source in every case.
///
/// [CR 111.10a]: https://yawgatog.com/resources/magic-rules/#R11110a
#[inline]
pub fn is_consumed(a: &Ability) -> bool {
    a.kind() == AbilityKind::Mana && a.cost().mana.is_zero() && has_consuming_parts(a)
}

/// Whether the parts of `a`'s cost are the sacrifice or the exile of the permanent it is on, with
/// an optional {T}. A card in a hand exiles itself too ([`is_hand_mana`]), but is no permanent.
#[inline]
fn has_consuming_parts(a: &Ability) -> bool {
    match a.cost().parts() {
        [CostPart::TAP, CostPart::SACRIFICE]
        | [CostPart::SACRIFICE, CostPart::TAP]
        | [CostPart::SACRIFICE] => true,
        [CostPart::TAP, CostPart::EXILE] | [CostPart::EXILE, CostPart::TAP] | [CostPart::EXILE] => {
            a.exiles_permanent()
        }
        _ => false,
    }
}

/// Whether a mana ability sacrifices or exiles its source without tapping it.
pub(super) fn is_consumed_without_tap(a: &Ability) -> bool {
    is_consumed(a) && !a.cost().does(CostAction::Tap)
}

/// Refuses any [`vellum_card::ManaChange`] variant that the engine does not implement yet.
pub(super) fn check_mana_changes(def: &CardDef) -> Result<(), super::TableError> {
    use vellum_card::{Added, ManaChange, Tapped};
    let supported_added = |added: Added| match added {
        Added::Of(mana) => mana.amount > 0 && mana.colors.is_power_of_two(),
        Added::TypeProduced
        | Added::TypeProducedPerNamesake(_)
        | Added::Counted(..)
        | Added::ChosenColor => true,
        Added::AnyColor(n) => n > 0,
    };
    let supported_replacement = |change: ManaChange| {
        matches!(change, ManaChange::ReplaceIfAtLeast { min_amount, replacement, .. }
            if min_amount >= 1 && supported_added(Added::Of(replacement)))
            || matches!(
                change,
                ManaChange::ReplaceWithChosen { .. } | ManaChange::ReplaceType { .. }
            )
    };
    for face in def.faces {
        for ability in face.abilities.iter().chain(face.grants) {
            if let Some(change) = ability.changes_mana() {
                let ok = matches!(
                    *change,
                    ManaChange::Adds {
                        tapped: Tapped::A(_)
                            | Tapped::Your(_)
                            | Tapped::ForItsController(_)
                            | Tapped::AttachedTo,
                        added,
                        ..
                    } if supported_added(added) && change.adds_what_it_asks()
                ) || matches!(*change, ManaChange::Multiplies { by, .. } if by >= 2)
                    || matches!(
                        *change,
                        ManaChange::AddsChosenColor { .. }
                            | ManaChange::AddsWhenTappedForChosenColor { .. }
                    )
                    || supported_replacement(*change)
                    // The mana remembers no choice, card or rider of the permanent that adds it.
                    || matches!(*change, ManaChange::MayAddRestricted { added, instead, spend, .. }
                        if supported_added(Added::Of(added))
                            && instead.is_none_or(|(_, more)| supported_added(Added::Of(more)))
                            && spend.rider.is_none()
                            && !spend.cast.reads_chosen()
                            && spend.also != vellum_card::AlsoPays::LastExiledWithThis);
                if !ok {
                    return Err(super::TableError::ManaChange { card: def.name });
                }
            }
            if let Behavior::Data(effect) = ability.body()
                && effect.any(&|instruction| {
                    matches!(
                        instruction,
                        Effect::ChangeMana { change, .. }
                            if !(matches!(
                                **change,
                                ManaChange::Adds {
                                    tapped: Tapped::A(_)
                                        | Tapped::Your(_)
                                        | Tapped::ForItsController(_),
                                    added,
                                    ..
                                } if supported_added(added) && change.fits_an_effect()
                            ) || matches!(**change, ManaChange::Multiplies { by, .. } if by >= 2)
                                || supported_replacement(**change)
                                || matches!(
                                    **change,
                                    ManaChange::ChosenColorInstead { .. }
                                        | ManaChange::ColorlessOf { .. }
                                        | ManaChange::ColoredBecomes(_)
                                ))
                    )
                })
            {
                return Err(super::TableError::ManaChange { card: def.name });
            }
        }
    }
    Ok(())
}

/// Whether an ability is a mana ability activated only as a sorcery whose cost is mana and the
/// return of its permanent to its owner's hand, as "{R}, Return this creature to its owner's
/// hand: Add {C}{C}{R}. Activate only as a sorcery." The mana solver never activates one:
/// priority offers it as an activation of its own, at sorcery timing.
#[inline]
pub fn is_sorcery_mana(a: &Ability) -> bool {
    a.kind() == AbilityKind::Mana
        && a.timing() == vellum_card::Timing::Sorcery
        && !a.cost().mana.is_zero()
        && a.cost().mana.x == 0
        && matches!(a.cost().parts(), [CostPart::RETURN_THIS])
}
