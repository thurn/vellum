//! Rule changes that stop activating abilities: "Activated abilities of sources with the chosen
//! name can't be activated unless they're mana abilities.", the same without that exception,
//! "Activated abilities of artifacts can't be activated.", "Enchanted player can't activate abilities that aren't mana abilities or
//! loyalty abilities.", "that player can't ... activate abilities" and, of one permanent an effect named, "Its activated abilities can't be
//! activated for as long as it remains tapped."
//!
//! Implements: none. Reads rule changes after continuous effects have applied.

use vellum_card::{AbilitySources, Filter, Governed, Objects, Players, When, Words};

use super::{maker_of, named, player_rules_of};
use crate::bitboard::Bitboard;
use crate::card::{Ability, Types};
use crate::filter::{self, Evaluate};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Derived, RuleKind, Rules, State, Zone};
use crate::table::{Capability, GameTable};

/// The rule changes in force that keep `player` from activating the activated abilities of
/// some sources, as "Activated abilities of sources with the chosen name can't be activated
/// unless they're mana abilities." and "Activated abilities of artifacts can't be activated."
/// do (see [CR 602.5]): "A player can't begin to activate an ability that's prohibited from
/// being activated." A prohibition beats a permission (see [CR 101.2]): "When a rule or effect
/// allows or directs something to happen, and another effect states that it can't happen, the
/// "can't" effect takes precedence." While none is in force, one AND and nothing else to ask;
/// while one is, [`unprohibited`] says which sources it stops.
///
/// [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
#[inline]
pub(crate) fn prohibitions<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Rules {
    // The table's set first: in a game whose cards make no such change, the state is not read.
    let of_kind = t.rules_prohibiting_activation();
    if of_kind.is_empty() {
        return Rules::NONE;
    }
    // A lock on the permanents an effect named is in force for every player while such an effect
    // is ([`locked_by_effects`]).
    let on_permanents = if locked_by_effects(s, t).is_empty() {
        Rules::NONE
    } else {
        t.rules_of(RuleKind::CantActivateOn)
    };
    stopping(s, t, player, of_kind).union(on_permanents)
}

/// Of the rule changes `of_kind`, those in force for `player` that stop them from activating
/// something now. Every reader of the bans on all abilities ([`RuleKind::CantActivateAny`]) asks
/// for them here, because one about "their own turns" ([`When::OnlyOnOwnTurn`]) is in force for
/// every player and stops all but the active one. With no ban on all abilities in force, this is
/// one AND more than the rules in force.
#[inline]
fn stopping<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, of_kind: Rules) -> Rules {
    let in_force = s.rules_for(player).common(of_kind);
    if in_force
        .common(t.rules_of(RuleKind::CantActivateAny))
        .is_empty()
    {
        return in_force;
    }
    without_own_turn(s, t, player, in_force)
}

/// `in_force` without the changes that stop `player` only during other players' turns, if it is
/// `player`'s turn (see [CR 102.1]): "The active player is the player whose turn it is." Whose turn
/// it is is read each time, so nothing has to change as the turn passes.
///
/// [CR 102.1]: https://yawgatog.com/resources/magic-rules/#R1021
#[cold]
#[inline(never)]
fn without_own_turn<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    in_force: Rules,
) -> Rules {
    if s.turn().active() != player {
        return in_force;
    }
    (in_force.iter())
        .filter(|&id| t.rule(id).when != When::OnlyOnOwnTurn)
        .fold(Rules::NONE, Rules::with)
}

/// The permanents that resolved effects keep every player from activating the activated abilities
/// of, mana abilities among them (see [CR 602.5]): "A player can't begin to activate an ability
/// that's prohibited from being activated." In a game with no card that says it, one load and a
/// test.
///
/// [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
#[inline]
fn locked_by_effects<L: Layout>(s: &State<L>, t: &GameTable) -> Bitboard<L::Slot> {
    let of_kind = t.rules_of(RuleKind::CantActivateOn);
    if of_kind.is_empty() {
        return Bitboard::EMPTY;
    }
    s.under_effect_rules(of_kind)
}

/// Whether one of `rules` ([`prohibitions`]) stops abilities of every source, all of them
/// ([`RuleKind::CantActivateAny`]) or all but mana abilities and loyalty abilities
/// ([`Governed::ActivateAbilitiesExceptManaAndLoyalty`]), so that each ability of a source is asked
/// about ([`bans_ability`]).
#[inline]
pub(crate) fn asks_each_ability(t: &GameTable, rules: Rules) -> bool {
    !rules.common(of_every_source(t)).is_empty()
}

/// The rule changes of the game that stop abilities of every source, wherever it is.
#[inline]
fn of_every_source(t: &GameTable) -> Rules {
    t.rules_of(RuleKind::CantActivateExceptLoyalty)
        .union(t.rules_of(RuleKind::CantActivateAny))
        .union(t.rules_of(RuleKind::CantCycleCards))
}

/// Whether a rule change in force about every source keeps `player` from activating `a`, an
/// activated ability that is neither a mana ability nor a special action: any such ability, any
/// but a loyalty ability (see [CR 606.2]: "An activated ability with a loyalty symbol in its
/// cost is a loyalty ability."), or a cycling ability. Two loads and a test in a game with no such
/// card.
///
/// [CR 606.2]: https://yawgatog.com/resources/magic-rules/#R6062
#[inline]
pub(crate) fn bans_ability<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    a: &Ability,
) -> bool {
    let of_kind = of_every_source(t);
    if of_kind.is_empty() {
        return false;
    }
    let in_force = stopping(s, t, player, of_kind);
    if in_force.is_empty() {
        return false;
    }
    !in_force
        .common(t.rules_of(RuleKind::CantActivateAny))
        .is_empty()
        || (!a.is_loyalty()
            && !in_force
                .common(t.rules_of(RuleKind::CantActivateExceptLoyalty))
                .is_empty())
        || (a.is_cycling()
            && !in_force
                .common(t.rules_of(RuleKind::CantCycleCards))
                .is_empty())
}

/// Whether a rule change in force keeps `player` from activating any activated ability at all, mana
/// abilities among them, as "that player can't ... activate abilities" does
/// ([`RuleKind::CantActivateAny`]). One that leaves mana abilities, as "players can't ... activate
/// abilities that aren't mana abilities" does, stops none here (see [CR 101.2]): "When a rule or
/// effect allows or directs something to happen, and another effect states that it can't happen,
/// the "can't" effect takes precedence."
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
#[inline]
fn all_banned<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    let of_kind = t.rules_of(RuleKind::CantActivateAny);
    !of_kind.is_empty()
        && stopping(s, t, player, of_kind).iter().any(|id| {
            matches!(
                t.rule(id).what,
                Governed::ActivateAbilities {
                    mana_abilities: true,
                    ..
                }
            )
        })
}

/// Of `objects`, those with an activated ability other than a mana ability that `player` may
/// activate as far as `rules` ([`prohibitions`]) say: a source with a prohibited name, wherever
/// it is, and a permanent a filter accepts are left out. Where a rule leaves only loyalty
/// abilities, a source with none and no special action is left out, and where one leaves no
/// ability at all, a source with no special action. Their other abilities are refused one by one
/// ([`bans_ability`]).
#[cold]
#[inline(never)]
pub(crate) fn unprohibited<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    rules: Rules,
    player: Seat,
    objects: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    if objects.is_empty() {
        return objects;
    }
    let mut allowed = objects;
    let all_or_except_loyalty = t
        .rules_of(RuleKind::CantActivateAny)
        .union(t.rules_of(RuleKind::CantActivateExceptLoyalty));
    if !rules.common(all_or_except_loyalty).is_empty() {
        let all = !(rules.common(t.rules_of(RuleKind::CantActivateAny))).is_empty();
        allowed = allowed.filter(|slot| {
            (s.abilities(t, slot)).any(|(_, a)| !all && a.is_loyalty() || a.is_special_action())
        });
    }
    let named = rules.common(
        t.rules_of(RuleKind::CantActivateNamed)
            .union(t.rules_of(RuleKind::CantActivateNamedMana)),
    );
    if !named.is_empty() {
        allowed = named::unnamed(s, t, named, player, allowed);
    }
    let filtered = rules.common(
        t.rules_of(RuleKind::CantActivateFiltered)
            .union(t.rules_of(RuleKind::CantActivateMana)),
    );
    if !filtered.is_empty() {
        let permanents = allowed & s.in_zone(Zone::Battlefield);
        let lock = lock(s, t, filtered, player);
        allowed &= !permanents.filter(|slot| lock.stops(slot, s.derived(slot)));
        // Cards a rule stops by their zone are no permanents, and are named one by one.
        allowed &= !lock.slots;
    }
    allowed & !locked_by_effects(s, t)
}

/// Whether `player` can't activate the loyalty abilities of the permanent in `slot`, as "Your
/// opponents can't ... activate planeswalkers' loyalty abilities this turn." says (see
/// [CR 602.5]): "A player can't begin to activate an ability that's prohibited from being
/// activated." The permanent's other abilities are not stopped, and neither are the loyalty
/// abilities of a permanent that is no planeswalker. One test in a game whose cards have no such
/// rule.
///
/// [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
#[inline]
pub(crate) fn loyalty_prohibited<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> bool {
    let of_kind = t.rules_of(RuleKind::CantActivateLoyalty);
    !of_kind.is_empty() && loyalty_stopped(s, t, s.rules_for(player).common(of_kind), slot)
}

/// Whether one of `rules`, those in force for a player, stops the loyalty abilities of the
/// permanent in `slot`.
#[cold]
#[inline(never)]
fn loyalty_stopped<L: Layout>(s: &State<L>, t: &GameTable, rules: Rules, slot: L::Slot) -> bool {
    rules.iter().any(|id| {
        matches!(
            t.rule(id).what,
            Governed::ActivateLoyaltyAbilities(Objects::All {
                filter: Filter::Types(types),
                ..
            }) if s.derived(slot).types.intersects(types)
        )
    })
}

/// What the rule changes that stop activating the abilities of the permanents a filter accepts
/// stop for one player: the permanents of some card types, and others found one by one.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Lock<L: Layout> {
    /// Each permanent with one of these card types, after continuous effects.
    types: Types,
    /// And each of these permanents.
    slots: Bitboard<L::Slot>,
}

impl<L: Layout> Lock<L> {
    pub(crate) const NONE: Self = Self {
        types: Types::NONE,
        slots: Bitboard::EMPTY,
    };

    /// Puts bitmap restrictions into an existing set of exclusions.
    pub(crate) fn excluding(self, excluded: Bitboard<L::Slot>) -> Self {
        Self {
            slots: self.slots | excluded,
            ..self
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.types == Types::NONE && self.slots.is_empty()
    }

    /// The locked types when no individually matched permanent needs to be checked.
    #[inline]
    pub(crate) fn only_types(&self) -> Option<Types> {
        self.slots.is_empty().then_some(self.types)
    }

    /// Whether it stops the permanent in `slot`, whose derived characteristics are `d`.
    #[inline]
    pub(crate) fn stops(&self, slot: L::Slot, d: &Derived<L>) -> bool {
        d.types.intersects(self.types) || self.slots.contains(slot)
    }
}

/// Restrictions on the permanents whose mana abilities `player` can't activate, as "Activated abilities of
/// artifacts can't be activated." stops those of artifacts (see [CR 602.5], see [CR 605.3a]): "A
/// player may activate an activated mana ability whenever they have priority, whenever they are
/// casting a spell or activating an ability that requires a mana payment, or whenever a rule or
/// effect asks for a mana payment". Every search for mana sources asks this once, and in a game
/// whose cards stop no mana ability it is one test of its capabilities ([`Capability::ManaLocks`]).
///
/// [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
/// [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a
#[inline]
pub(crate) fn mana_locked<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Lock<L> {
    if !t.can(Capability::ManaLocks) {
        return Lock::NONE;
    }
    mana_locked_now(s, t, player)
}

/// [`mana_locked`] in a game whose cards stop some mana abilities. Out of line.
#[cold]
#[inline(never)]
fn mana_locked_now<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Lock<L> {
    if all_banned(s, t, player) {
        return Lock::NONE.excluding(s.in_zone(Zone::Battlefield));
    }
    let in_force = s
        .rules_for(player)
        .common(t.rules_of(RuleKind::CantActivateMana));
    let singled_out =
        locked_by_effects(s, t) | locked_by_name(s, t, player, s.in_zone(Zone::Battlefield));
    if in_force.is_empty() {
        return Lock::NONE.excluding(singled_out);
    }
    if let Some(types) = simple_lock_types(t, in_force) {
        Lock {
            types,
            slots: singled_out,
        }
    } else {
        lock(s, t, in_force, player).excluding(singled_out)
    }
}

/// Of `objects`, those with a name whose mana abilities `player` can't activate, as "Activated
/// abilities of sources with the chosen name can't be activated." says.
fn locked_by_name<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    objects: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    let in_force = s
        .rules_for(player)
        .common(t.rules_of(RuleKind::CantActivateNamedMana));
    if in_force.is_empty() {
        return Bitboard::EMPTY;
    }
    objects & !named::unnamed(s, t, in_force, player, objects)
}

/// Whether `player` can't activate the mana ability of the card in `slot`, in a hand or a
/// graveyard. A ban on every ability or on "sources with the chosen name" reaches it there, and one
/// on permanents
/// ([`mana_locked`]) does not (see [CR 109.2]): "If a spell or ability uses a description of an
/// object that includes a card type or subtype, but doesn't refer to a specific zone or include
/// the word 'card,' 'spell,' 'source,' or 'scheme,' it means a permanent of that card type or
/// subtype on the battlefield." A player who may use the mana abilities of lands they control alone
/// ([`vellum_card::MANA_ONLY_FROM_LANDS`]) can't use a card's either. One test in a game whose cards stop no mana ability.
///
/// [CR 109.2]: https://yawgatog.com/resources/magic-rules/#R1092
#[inline]
pub(crate) fn card_mana_locked<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> bool {
    t.can(Capability::ManaLocks)
        && (all_banned(s, t, player)
            || crate::mana::plays_from_lands(s, t, player)
            || !locked_by_name(s, t, player, Bitboard::single(slot)).is_empty())
}

/// The locked card types when every rule in force stops some card types for each player.
#[inline]
pub(crate) fn simple_lock_types(t: &GameTable, rules: Rules) -> Option<Types> {
    rules
        .without(t.rules_locking_types())
        .is_empty()
        .then(|| types_of(t, rules))
}

/// The card types the rule changes `rules`, each of [`GameTable::rules_locking_types`], stop
/// the abilities of.
#[inline]
fn types_of(t: &GameTable, rules: Rules) -> Types {
    rules
        .iter()
        .fold(Types::NONE, |types, id| types.union(t.locked_types(id)))
}

/// What the rule changes `rules`, each about the permanents a filter accepts, keep `player` from
/// activating the activated abilities of. Each permanent that makes one of them reads
/// its filter for its own controller and through its own words (see [CR 109.5]): "For a static
/// ability, this is the current controller of the object it's on." The filter is read of each
/// permanent's characteristics after continuous effects, so an artifact made a creature is both
/// (see [CR 109.2]): "If a spell or ability uses a description of an object that includes a card
/// type or subtype, but doesn't refer to a specific zone or include the word 'card,' 'spell,'
/// 'source,' or 'scheme,' it means a permanent of that card type or subtype on the battlefield."
/// A permanent that has lost the ability that makes a change makes none (see [CR 613.1f]).
///
/// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
/// [CR 109.2]: https://yawgatog.com/resources/magic-rules/#R1092
/// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
///
/// A rule change for each player whose filter reads neither its maker's controller nor its
/// words is the same whichever permanent makes it, and the layers put it in force for `player`
/// only while one with the ability does ([`State::rules_for`]), so its filter is read once,
/// with no search for its makers. Most are of that kind, as "Activated abilities of artifacts
/// can't be activated." is, and most of those name card types alone, which the lock keeps as
/// types.
#[cold]
#[inline(never)]
fn lock<L: Layout>(s: &State<L>, t: &GameTable, rules: Rules, player: Seat) -> Lock<L> {
    let of_types = rules.common(t.rules_locking_types());
    let mut out = Lock {
        types: types_of(t, of_types),
        slots: Bitboard::EMPTY,
    };
    let mut of_makers = Rules::NONE;
    for id in rules.without(of_types).iter() {
        let rule = t.rule(id);
        let Governed::ActivateAbilities { sources, .. } = rule.what else {
            continue;
        };
        let AbilitySources::Matching(sources) = sources else {
            of_makers = of_makers.with(id);
            continue;
        };
        if !matches!(rule.players, Players::EachPlayer) || reads_its_maker(sources) {
            of_makers = of_makers.with(id);
        } else if let Filter::Types(types) = sources {
            out.types = out.types.union(types);
        } else {
            out.slots |= matching(s, t, sources, player, &Words::NONE);
        }
    }
    if !of_makers.is_empty() {
        out.slots |= locked_by_makers(s, t, of_makers, player);
    }
    out
}

/// [`lock`] for rule changes whose filters are read for each permanent that makes them.
fn locked_by_makers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    rules: Rules,
    player: Seat,
) -> Bitboard<L::Slot> {
    let lost = s.any_abilities_lost();
    let mut out = Bitboard::EMPTY;
    for (maker, d) in s.permanents_with_derived() {
        for id in player_rules_of(s, t, maker).common(rules).iter() {
            let rule = t.rule(id);
            let Governed::ActivateAbilities { sources, .. } = rule.what else {
                continue;
            };
            let applies = matches!(rule.players, Players::EachPlayer)
                || filter::is_for(&rule.players, player, d.controller);
            // A player may have paid to ignore it (see CR 116.2d).
            if applies
                && (!lost || maker_of(s, t, maker, id).is_some())
                && !crate::game::ignoring::ignores(s, t, maker, player)
            {
                match sources {
                    AbilitySources::Matching(sources) => {
                        out |= matching(s, t, sources, d.controller, &s.words_of(maker));
                    }
                    // "Enchanted permanent['s] ... activated abilities can't be activated."
                    AbilitySources::ChosenPermanent => out |= s.chosen_as_entered(maker),
                    // "Activate abilities of cards in graveyards": every card there.
                    AbilitySources::InZone(zone) => out |= s.in_zone(zone),
                    AbilitySources::AttachedTo => {
                        if let Some(host) = s.object(maker).attached_to() {
                            out.insert(host);
                        }
                    }
                    AbilitySources::Named(_)
                    | AbilitySources::Others(_)
                    | AbilitySources::GraveyardMatching(_)
                    | AbilitySources::Any
                    | AbilitySources::PowerUp => {}
                }
            }
        }
    }
    out
}

/// The permanents `sources` accepts, read for `you` through `words`.
fn matching<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sources: Filter,
    you: Seat,
    words: &Words,
) -> Bitboard<L::Slot> {
    sources.select(s, t, s.in_zone(Zone::Battlefield), you, words)
}

/// Whether `filter` reads the controller or the words of the permanent that makes the rule
/// change it is part of: "you" and the color words and subtypes a text change can change.
#[allow(clippy::too_many_lines, reason = "one arm per filter")]
fn reads_its_maker(filter: Filter) -> bool {
    match filter {
        // A spell's targets are compared with the maker and read for its controller.
        Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::OwnedByController
        | Filter::EnchantedByYou
        | Filter::AttackingPlayer(_)
        | Filter::ProtectedBy(_)
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::AttackedYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::DiscardedByYouThisTurn
        | Filter::ExiledWithCardsNamed(_)
        | Filter::GraveArrival(_)
        | Filter::EnteredSinceYourLastTurnEnded
        | Filter::EnteredUnderYouThisTurn
        | Filter::PutPlusOneCounterOnThisTurn
        | Filter::PutCounterOnThisTurn
        | Filter::SharesColorWithLibraryTop
        | Filter::Targets { .. } => true,
        Filter::Not(filter)
        | Filter::EquippedWith(filter)
        | Filter::ControllerControls(filter)
        | Filter::ControllerHasAtMost(_, filter) => reads_its_maker(*filter),
        Filter::All(filters) | Filter::AnyOf(filters) => {
            filters.iter().any(|&filter| reads_its_maker(filter))
        }
        Filter::Any
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::Historic
        | Filter::Keywords(_)
        | Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::SharesMostCommonColor
        | Filter::SharesColorWithLastSpellCast
        | Filter::SharesColorWithActivationMana
        | Filter::Colored
        | Filter::ColorNotedInDraft(_)
        | Filter::CreatureTypeNotedInDraft(_)
        | Filter::CreatureTypeCountAtLeast(_)
        | Filter::Tapped
        | Filter::EnteredThisTurn
        | Filter::CameUnderControlThisTurn
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::CastThisTurnByYou
        | Filter::RepresentedByCard
        | Filter::PaidWithManaFrom(_)
        | Filter::SpellCastOrdinalThisTurn(_)
        | Filter::HasDealtDamage
        | Filter::HasDealtCombatDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::AttackedThisCombat
        | Filter::EnlistedThisCombat
        | Filter::TurnedUpThisTurn
        | Filter::Past(_)
        | Filter::ActivatedThisTurn
        | Filter::CouldHaveAttackedThisTurn
        | Filter::BlockedThisTurn
        | Filter::AttackedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep
        | Filter::WithCounter(_)
        | Filter::CountersAtLeast(..)
        | Filter::Token
        | Filter::Commander
        | Filter::NameFirstPrintedIn(_)
        | Filter::Named(_)
        | Filter::NameNotedInDraft(_)
        | Filter::SameNameAs(_)
        | Filter::SameNameAsSplicedOnto(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::SharesColorWithObjects(_)
        | Filter::SharesOneOf(..)
        | Filter::CouldBeTargetedBy(_)
        | Filter::LastCardDrawnThisTurn
        | Filter::TargetedByAbilityOf(_)
        | Filter::EnchantableByAll(_)
        | Filter::CouldEnchant(_)
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::AttackingSameAs(_)
        | Filter::OneOf(_)
        | Filter::CreatedWithThis
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
        | Filter::Stat { .. }
        | Filter::HasWarp
        | Filter::HasForetell
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::Goaded
        | Filter::Renowned
        | Filter::Stickered(_)
        | Filter::Suspected
        | Filter::Prepared
        | Filter::Greatest(..)
        | Filter::SameNameAsSpellCastThisTurn
        | Filter::GreatestOfController(..)
        | Filter::GreatestAmong(..)
        | Filter::LeastOfController(..)
        | Filter::Least(..)
        | Filter::SharesNameWithAnother(_)
        | Filter::SharesCreatureTypeWith(_)
        | Filter::SharesColorWith(_)
        | Filter::SharesLandTypeWith(_)
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Transformed
        | Filter::Nameless
        | Filter::Saddled
        | Filter::HasFlashback
        | Filter::HasFreerunning
        | Filter::HasDisguise
        | Filter::HasMadness
        | Filter::HasMorph
        | Filter::HasProtection
        | Filter::HasPartner
        | Filter::HasAwaken
        | Filter::HasMutate
        | Filter::HasCascade
        | Filter::HasDisturb
        | Filter::HasEmbalm
        | Filter::HasEternalize
        | Filter::HasKicker
        | Filter::HasCycling
        | Filter::HasUnearth
        | Filter::HasLevelUp
        | Filter::HasModular
        | Filter::HasFading
        | Filter::HasCumulativeUpkeep
        | Filter::HasSuspend
        | Filter::CommanderKeyword(_)
        | Filter::HasAdventure
        | Filter::EnchantsCreature
        | Filter::DoubleFaced
        | Filter::Modal
        | Filter::CastFrom(_)
        | Filter::CrewedByThisThisTurn
        | Filter::BandedWithThis
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::CrewedThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::Modified
        | Filter::Equipped
        | Filter::Enchanted { .. }
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::EnchantedByAnother
        | Filter::SharesCreatureTypeWithThis
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasTapAbility
        | Filter::HasRampage
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::WithToxic
        | Filter::NoAbilities
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::ManaCostHasColor(_)
        | Filter::HasPhyrexianMana
        | Filter::InZone(_)
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayerOrPlaneswalkers(_)
        | Filter::AttackingAlone
        | Filter::AttackingAnotherPlayerThan(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked => false,
    }
}
