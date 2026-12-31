//! What a rule change makes spells cost ([`SpellCost`]).

use super::{Governed, RuleChange, When};
use crate::characteristics::Types;
use crate::cost::CostPart;
use crate::effect::{Amount, Condition, Objects, Players};
use crate::filter::Filter;
use crate::mana::{ManaColor, ManaCost};

/// How a [`Governed::SpellCosts`] changes a spell's total cost ([CR 601.2f]).
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SpellCost {
    /// "Cost {N} more to cast": a cost increase of N generic mana.
    More(u8),
    /// "Each spell costs {N} more to cast except during its controller's turn.": [`SpellCost::More`]
    /// for a caster who is not the active player. The caster is asked, and not the controller of
    /// the permanent that says it. Defense Grid.
    MoreOffTurn(u8),
    /// Raises the generic cost by the amount evaluated as the total cost is determined.
    MoreBy(&'static Amount),
    /// "Cost {N} less to cast": a cost reduction, which reduces only generic mana and never
    /// below none ([CR 601.2f]): "If the mana component of the total cost is reduced to
    /// nothing by cost reduction effects, it is considered to be {0}. It can't be reduced to
    /// less than {0}."
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    Less(u8),
    /// Reduce the generic mana only when the caster announces this cost ([CR 601.2b]):
    /// "the player announces their intentions to pay any or all of those costs".
    ///
    /// [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b
    LessForKind(crate::CastingKind, u8),
    /// "Buyback costs cost {N} less": reduce only the generic mana of the buyback cost that the
    /// caster pays, never the spell's own cost. A buyback cost with no generic mana stays as it is,
    /// and all such reductions together take no more than it has ([CR 601.2f]). Memory Crystal.
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    LessForBuyback(u8),
    /// "Flashback costs your opponents pay cost {2} more": [`SpellCost::More`] only when the
    /// caster announces this kind of cost ([CR 601.2b]). Catalyst Stone.
    ///
    /// [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b
    MoreForKind(crate::CastingKind, u8),
    /// "Cost {1} less to cast for each [object]": a cost reduction of as much generic mana as
    /// the amount is as the total cost is determined, with the same limits as [`Less`]
    /// ([CR 601.2f]). Read with the object with the ability as "this" and its controller as
    /// "you": of a spell's own ability ([`crate::Ability::affinity`]), the spell and its
    /// caster. Affinity for artifacts, "This spell costs {1} less to cast for each creature on
    /// the battlefield.", and "Creature spells you cast cost {1} less to cast for each +1/+1
    /// counter on this creature." say it.
    ///
    /// [`Less`]: SpellCost::Less
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    LessBy(&'static Amount),
    /// "Flashback {8}{W}{W}. This spell costs {X} less to cast this way, where X is [amount]":
    /// [`SpellCost::LessBy`] only when the caster announces this kind of cost, as
    /// [`SpellCost::LessForKind`] is ([CR 601.2b]). The same card cast for its mana cost, or cast
    /// for a cost an effect gives it, costs what it did. Visions of Glory.
    ///
    /// [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b
    LessByForKind(crate::CastingKind, &'static Amount),
    /// [`SpellCost::LessBy`] whose amount is about the spell being cast, not about the object with
    /// the ability: "Your commander costs {1} less to cast for each time it's been cast from the
    /// command zone this game." The amount is read with the spell as "this" and the controller of
    /// the object with the ability as "you", as the total cost is determined ([CR 601.2f]), so each
    /// of two commanders is counted apart. It comes off after the increase of [CR 903.8]. Myth
    /// Unbound.
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    /// [CR 903.8]: https://yawgatog.com/resources/magic-rules/#R9038
    LessByItsOwn(&'static Amount),
    /// [`SpellCost::LessBy`] of only the next spell the filter accepts that the player casts,
    /// started by a resolving effect until end of turn: "the next instant or sorcery spell you cast
    /// this turn costs {X} less to cast, where X is this creature's power as this ability
    /// resolves." The amount is read once, as the effect begins ([CR 608.2h]). It ends as such a
    /// spell becomes cast ([CR 601.2i]), whether or not that spell had generic mana to reduce, and
    /// a spell the filter refuses leaves it. Two such effects both reduce the same spell. A copy
    /// of a spell is not cast. Maelstrom Muse.
    ///
    /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    NextLessBy(&'static Amount),
    /// "The next [kind of] spell you cast this turn has undaunted" ([CR 702.125a]): "Undaunted means
    /// “This spell costs {1} less to cast for each opponent you have.”" Started by a resolving
    /// effect until end of turn, for the next spell the filter accepts, and ended by that spell as
    /// [`SpellCost::NextLessBy`] is. The caster's opponents are counted as the total cost is
    /// determined, not as the effect begins, and one who has left the game is not among them (see
    /// CR 702.125b). A spell that two such effects are about has two instances, and each applies (see
    /// CR 702.125c), so no [`crate::Keywords`] bit says it. Võx, Child of the Collective.
    ///
    /// [CR 702.125a]: https://yawgatog.com/resources/magic-rules/#R702125a
    NextUndaunted,
    /// "The next noncreature spell you cast this turn has affinity for artifacts.": grant affinity
    /// for these permanents to only the next spell the filter accepts that the player casts,
    /// started by a resolving effect until end of turn ([CR 702.41a]): "“Affinity for [text]”
    /// means “This spell costs {1} less to cast for each [text] you control.”" The permanents its
    /// caster controls are counted as the spell's total cost is determined, and not as the effect
    /// begins, which is what tells it from [`SpellCost::NextLessBy`]. It ends as
    /// [`SpellCost::NextLessBy`] does, and two such effects each lower the same spell's cost
    /// ([CR 702.41b]). The filter leaves out "you control". Don & Raph, Hard Science.
    ///
    /// [CR 702.41a]: https://yawgatog.com/resources/magic-rules/#R70241a
    /// [CR 702.41b]: https://yawgatog.com/resources/magic-rules/#R70241b
    NextAffinity(&'static Filter),
    /// "Cost {W}{U}{B}{R}{G} less to cast": a cost reduction by an amount of mana with colored
    /// or colorless symbols. Each symbol takes away one of its type ([CR 118.7c]): "If a cost is
    /// reduced by an amount of colored mana that exceeds its mana component of that color, the
    /// cost's mana component of that color is reduced to nothing and the cost's generic mana
    /// component is reduced by the difference." The reduction has no {X}, hybrid or Phyrexian
    /// symbol. Aang, Master of Elements's.
    ///
    /// [CR 118.7c]: https://yawgatog.com/resources/magic-rules/#R1187c
    LessMana(&'static ManaCost),
    /// "Cost {R}{G} less to cast. This effect reduces only the amount of colored mana you pay.": a
    /// reduction by colored symbols as [`SpellCost::LessMana`] makes, but a symbol the cost has
    /// none left of reduces nothing, where [CR 118.7b] and [CR 118.7c] would have it reduce
    /// generic mana. A spell that costs {2}{G} costs {2}. A hybrid, monocolored hybrid or
    /// Phyrexian symbol of the color is colored mana too. The reduction has only symbols of the
    /// five colors. Bard Class's.
    ///
    /// [CR 118.7b]: https://yawgatog.com/resources/magic-rules/#R1187b
    /// [CR 118.7c]: https://yawgatog.com/resources/magic-rules/#R1187c
    LessColoredMana(&'static ManaCost),
    /// "Cost {W} more to cast": a cost increase by colored symbols, added to a mana cost, to an
    /// alternative cost and to a spell cast without paying its mana cost alike. It is added before
    /// any reduction ([CR 601.2f]): "The total cost is the mana cost or alternative cost (as
    /// determined in rule 601.2b), plus all additional costs and cost increases, and minus all cost
    /// reductions." So [`SpellCost::Less`] leaves it, and a reduction of its color takes it away.
    /// The spell's mana value stays what it was. It has only symbols of the five colors, and its
    /// filter reads no target. Derelor.
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    MoreColoredMana(&'static ManaCost),
    /// "Cost {U} less to cast for each [object]": [`SpellCost::LessMana`] of this mana, once for
    /// each of the amount, which is read as [`SpellCost::LessBy`]'s is. A colored symbol the cost
    /// lacks reduces its generic mana ([CR 118.7b]): "If a cost is reduced by an amount of colored
    /// or colorless mana, but the cost doesn't require mana of that type, the cost is reduced by
    /// that amount of generic mana." Eluge, the Shoreless Sea's "{U} (or {1})".
    ///
    /// [CR 118.7b]: https://yawgatog.com/resources/magic-rules/#R1187b
    LessManaForEach(&'static (ManaCost, Amount)),
    /// "Cost {1} less to cast for each card type they share with [objects]": a cost reduction of
    /// {1} for each different card type that both the spell and at least one of the objects have,
    /// with the same limits as [`SpellCost::Less`]. It counts types, not objects
    /// ([CR 205.2b]): "Some objects have more than one card type ... Such objects satisfy the
    /// criteria for any effect that applies to any of their card types." An artifact creature
    /// spell costs {2} less with an artifact card and a creature card among them. The objects are
    /// read with the object with the ability as "this": Cemetery Prowler's "cards exiled with
    /// this creature".
    ///
    /// [CR 205.2b]: https://yawgatog.com/resources/magic-rules/#R2052b
    LessPerSharedCardType(&'static Objects),
    /// "Costs {1} less to cast for each of the chosen colors it is": a cost reduction of {1} for
    /// each color that both the spell and the permanent that says this have, the permanent's being
    /// the color or colors chosen as it entered ([`crate::ChosenKind::Color`],
    /// [`crate::ChosenKind::TwoColors`]), with the same limits as [`SpellCost::Less`]. A spell of
    /// both chosen colors costs {2} less ([CR 601.2f]), and a colorless spell costs what it did.
    /// Only a permanent's own static ability says it. Seal of the Guildpact.
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    LessPerChosenColor,
    /// "Each spell that would cost less than N mana to cast costs N mana to cast": a floor on
    /// the total mana, X counted at its value, applied after every increase and reduction,
    /// as an effect that directly affects the total cost ([CR 601.2f]): "Once the total
    /// cost is determined, any effects that directly affect the total cost are applied."
    /// The difference is generic mana, which any type of mana pays.
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    AtLeast(u8),
    /// Strive's "This spell costs {2}{U} more to cast for each target beyond the first.": a
    /// cost increase of this cost, colored symbols too, once for each target the spell has
    /// beyond its first, added to the total cost before reductions ([CR 601.2f]): "The total
    /// cost is the mana cost or alternative cost (as determined in rule 601.2b), plus all
    /// additional costs and cost increases, and minus all cost reductions." It is said only by a
    /// spell's own static ability, which works on the stack: Aerial Formation's and Consign to
    /// Dust's ([`crate::Ability::strive`]).
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    PerExtraTarget(&'static ManaCost),
    /// "Cost an additional N life to cast": an additional cost of N life for a spell that the
    /// filter accepts for what it targets ([CR 601.2f]): "The total cost is the mana cost or
    /// alternative cost (as determined in rule 601.2b), plus all additional costs and cost
    /// increases, and minus all cost reductions." A spell cast without paying its mana cost costs
    /// it too; a copy of a spell is not cast, so it doesn't. A player chooses only targets whose
    /// life they can pay ([CR 119.4]): "If a cost or effect allows a player to pay an amount of
    /// life greater than 0, the player may do so only if their life total is greater than or equal
    /// to the amount of the payment." The filter asks for a target ([`Filter::needs_a_target`]):
    /// Terror of the Peaks's "Spells your opponents cast that target this creature".
    ///
    /// [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    Life(u8),
    /// "Spells you cast cost {N} less to cast for each target.": a reduction of N generic mana
    /// for each different object or player the spell targets, however many times it names each.
    /// Its targets are chosen before the total cost is determined ([CR 601.2f]). Hinata,
    /// Dawn-Crowned.
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    LessPerTarget(u8),
    /// [`SpellCost::LessPerTarget`] as an increase: "Spells your opponents cast cost {1} more
    /// to cast for each target."
    MorePerTarget(u8),
    /// "Each instant and sorcery spell you cast costs {N} less to cast for each creature it
    /// targets.": a reduction of N generic mana for each different creature permanent on the
    /// battlefield the spell targets, however many times it names each. Players, spells,
    /// creature cards in other zones, and unchosen objects don't count. Its targets are chosen
    /// before the total cost is determined ([CR 601.2c], [CR 601.2f]). Battlefield Thaumaturge.
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    LessPerCreatureTarget(u8),
    /// "Reduce the generic cost if the target's controller satisfies the condition.": "This spell
    /// costs {3} less to cast if it targets a creature whose controller has eight or more cards in
    /// their graveyard." The rule's filter says what is targeted ([`Filter::Targets`]), and one
    /// target must be that and have such a controller. The condition is read with that controller
    /// as "you", so no other player's graveyard counts. The targets are chosen before the total
    /// cost is determined ([CR 601.2c], [CR 601.2f]), and the reduction takes generic mana alone,
    /// so the announced X keeps its value. A card not cast yet is priced where it is, but the spell
    /// has left that zone when its cost is determined ([CR 601.2a]), so a condition that counts
    /// cards in a graveyard counts [`Objects::Other`] ones. It is said only by a spell's own static ability, which
    /// works on the stack. Lullmage's Domination.
    ///
    /// [CR 601.2a]: https://yawgatog.com/resources/magic-rules/#R6012a
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    LessIfTargetController {
        /// The generic mana taken off.
        amount: u8,
        /// What the target's controller satisfies, as "you".
        condition: &'static Condition,
    },
    /// "Cost {1} less to cast for each card with the same name as that spell in [whose]
    /// graveyard": {1} less for each card there that shares a name with the spell being cast
    /// ([CR 201.2a]), never the spell's own card. Locket of Yesterdays.
    ///
    /// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
    LessPerSameNameInGraveyard { whose: Players },
    /// "Cost an additional [part] to cast for each [color] mana symbol in their mana costs": an
    /// additional cost ([CR 118.8]), the part once for each symbol of the color in the mana cost of
    /// the spell. A hybrid symbol with a half of the color, or a Phyrexian symbol of it, is one,
    /// whatever is paid for it. The mana cost counts also where it isn't paid, and generic mana or
    /// another additional cost never does. The part is a number of permanents to sacrifice, and
    /// [`Filter::Any`] accepts the spells. Drought.
    ///
    /// [CR 118.8]: https://yawgatog.com/resources/magic-rules/#R1188
    PartPerSymbol(&'static CostPart, ManaColor),
    /// "This spell costs that much life more to cast for each target": N life, as part of the
    /// total cost, for each different target of the spell that says it ([CR 601.2f]): "The total
    /// cost is the mana cost or alternative cost (as determined in rule 601.2b), plus all
    /// additional costs and cost increases, and minus all cost reductions." It is said only by a
    /// spell's own static ability, which works on the stack: Phyrexian Purge's. Only targets whose
    /// life the caster has can be chosen ([CR 119.4]): "If a cost or effect allows a player to
    /// pay an amount of life greater than 0, the player may do so only if their life total is
    /// greater than or equal to the amount of the payment."
    ///
    /// [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    LifePerTarget(u8),
}

impl SpellCost {
    /// Whether the change is to only the next spell a player casts, which a resolved effect starts
    /// and the casting of that spell ends.
    pub const fn is_of_the_next_spell(self) -> bool {
        matches!(
            self,
            SpellCost::NextLessBy(_) | SpellCost::NextUndaunted | SpellCost::NextAffinity(_)
        )
    }

    /// Whether the change depends on how many targets the spell has.
    pub const fn counts_targets(self) -> bool {
        matches!(
            self,
            SpellCost::LessPerTarget(_)
                | SpellCost::LessPerCreatureTarget(_)
                | SpellCost::MorePerTarget(_)
                | SpellCost::LifePerTarget(_)
        )
    }

    /// The condition the controller of a target must satisfy, if the change asks for one.
    pub const fn target_controller_condition(self) -> Option<&'static Condition> {
        if let SpellCost::LessIfTargetController { condition, .. } = self {
            Some(condition)
        } else {
            None
        }
    }
}

impl SpellCost {
    /// Whether the change is to a spell's colored symbols alone. What a target changes of the cost is
    /// found before the spell's own symbols are looked at, so no such change reads a target.
    pub(crate) const fn is_of_colored_mana(self) -> bool {
        matches!(
            self,
            SpellCost::LessColoredMana(_) | SpellCost::MoreColoredMana(_)
        )
    }

    /// Whether each symbol of a change by symbols is one the change can add or take away: none is
    /// an {X}, a hybrid or a Phyrexian symbol, whose choice no rule would make, and a change of
    /// colored mana alone has none but colored ones. True of every other change.
    pub(crate) const fn takes_its_symbols(self) -> bool {
        match self {
            SpellCost::LessMana(mana) | SpellCost::LessManaForEach((mana, _)) => {
                mana.x == 0 && mana.hybrid.is_empty()
            }
            SpellCost::LessColoredMana(mana) | SpellCost::MoreColoredMana(mana) => {
                mana.x == 0
                    && mana.hybrid.is_empty()
                    && mana.generic == 0
                    && mana.symbols[crate::mana::ManaColor::Colorless.index()] == 0
            }
            SpellCost::More(_)
            | SpellCost::MoreOffTurn(_)
            | SpellCost::MoreBy(_)
            | SpellCost::Less(_)
            | SpellCost::LessForKind(..)
            | SpellCost::LessForBuyback(_)
            | SpellCost::MoreForKind(..)
            | SpellCost::LessBy(_)
            | SpellCost::LessByForKind(..)
            | SpellCost::LessByItsOwn(_)
            | SpellCost::NextLessBy(_)
            | SpellCost::NextUndaunted
            | SpellCost::NextAffinity(_)
            | SpellCost::LessPerSharedCardType(_)
            | SpellCost::LessPerChosenColor
            | SpellCost::AtLeast(_)
            | SpellCost::PerExtraTarget(_)
            | SpellCost::Life(_)
            | SpellCost::LifePerTarget(_)
            | SpellCost::LessPerTarget(_)
            | SpellCost::LessPerCreatureTarget(_)
            | SpellCost::MorePerTarget(_)
            | SpellCost::LessIfTargetController { .. }
            | SpellCost::PartPerSymbol(..)
            | SpellCost::LessPerSameNameInGraveyard { .. } => true,
        }
    }
}

/// What a change to what `spells` cost has their caster do, in words.
pub(super) fn cost_words(spells: &str, change: SpellCost) -> String {
    match change {
        SpellCost::More(n) => format!("paying {n} more for {spells}"),
        SpellCost::MoreForKind(kind, n) => {
            format!("paying {n} more for the {kind:?} cost of {spells}")
        }
        SpellCost::LessForKind(kind, n) => {
            format!("paying {n} less for the {kind:?} cost of {spells}")
        }
        SpellCost::LessForBuyback(n) => {
            format!("paying {n} less for the buyback cost of {spells}")
        }
        SpellCost::Less(n) => format!("paying {n} less for {spells}"),
        SpellCost::MoreOffTurn(n) => {
            format!("paying {n} more for {spells} except during their own turn")
        }
        SpellCost::MoreBy(_) => format!("paying more for {spells} by a count"),
        SpellCost::LessBy(_) | SpellCost::LessByItsOwn(_) => {
            format!("paying less for {spells} by a count")
        }
        SpellCost::LessByForKind(kind, _) => {
            format!("paying less for the {kind:?} cost of {spells} by a count")
        }
        SpellCost::LessPerSharedCardType(_) => {
            format!("paying less for {spells} for each shared card type")
        }
        SpellCost::LessPerChosenColor => {
            format!("paying less for {spells} for each of the chosen colors")
        }
        SpellCost::NextUndaunted => {
            format!("paying less for the next of {spells} for each opponent")
        }
        SpellCost::NextLessBy(_) | SpellCost::NextAffinity(_) => {
            format!("paying less for the next of {spells} by a count")
        }
        SpellCost::LessPerSameNameInGraveyard { .. } => {
            format!("paying less for {spells} for each card with its name in a graveyard")
        }
        SpellCost::LessMana(_) | SpellCost::LessColoredMana(_) | SpellCost::LessManaForEach(_) => {
            format!("paying less mana for {spells}")
        }
        SpellCost::MoreColoredMana(_) => format!("paying more mana for {spells}"),
        SpellCost::PartPerSymbol(_, color) => {
            format!("paying one more cost for {spells} for each {color:?} mana symbol")
        }
        SpellCost::AtLeast(n) => format!("paying at least {n} for {spells}"),
        SpellCost::PerExtraTarget(_) => format!("paying more for {spells} for each extra target"),
        SpellCost::Life(n) => format!("paying {n} more life for {spells}"),
        SpellCost::LifePerTarget(n) => {
            format!("paying {n} more life for {spells} for each target")
        }
        SpellCost::LessPerTarget(n) => format!("paying {n} less for {spells} for each target"),
        SpellCost::LessPerCreatureTarget(n) => {
            format!("paying {n} less for {spells} for each creature it targets")
        }
        SpellCost::MorePerTarget(n) => format!("paying {n} more for {spells} for each target"),
        SpellCost::LessIfTargetController { amount, .. } => {
            format!("paying {amount} less for {spells} by who controls a target")
        }
    }
}

/// Undaunted ([`crate::Ability::undaunted`]): "This spell costs {1} less to cast for each opponent
/// you have."
pub static UNDAUNTED: RuleChange =
    RuleChange::costs_less_for_each(&Amount::PlayerCount(Players::EachOpponent));

/// Affinity for artifacts ([`crate::Ability::affinity`]): "This spell costs {1} less to cast
/// for each artifact you control."
pub static AFFINITY_FOR_ARTIFACTS: RuleChange =
    RuleChange::costs_less_for_each(&Amount::Count(&Objects::All {
        zone: crate::ids::Zone::Battlefield,
        filter: Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
    }));

impl RuleChange {
    /// "[Spells] [players] cast cost ...": a change to what casting the spells `spells`
    /// accepts costs `players` ([`Governed::SpellCosts`]).
    pub const fn spell_costs(players: Players, spells: Filter, change: SpellCost) -> RuleChange {
        RuleChange {
            players,
            what: Governed::SpellCosts {
                spells,
                change,
                nth: None,
            },
            when: When::AsUsual,
        }
    }

    /// "Unlock costs you pay cost {1} less.": a change to what `players` pay to unlock the doors
    /// of Rooms ([`Governed::UnlockCosts`]), made by a static ability. An unlock cost is paid to
    /// take a special action ([CR 116.2m]): "A player who controls a permanent that has one or
    /// more locked halves (see rule 709.5) may pay the mana cost of a locked half of that
    /// permanent to give that permanent the appropriate unlocked designation." Only
    /// [`SpellCost::Less`] and [`SpellCost::More`] say it.
    ///
    /// [CR 116.2m]: https://yawgatog.com/resources/magic-rules/#R1162m
    pub const fn unlock_costs(players: Players, change: SpellCost) -> RuleChange {
        RuleChange {
            players,
            what: Governed::UnlockCosts(change),
            when: When::AsUsual,
        }
    }

    /// "The first [spell] [players] cast each turn costs ...", or the nth: a change to what
    /// casting only the `nth` spell that `spells` accepts costs ([`Governed::SpellCosts`]).
    pub const fn nth_spell_costs(
        nth: u8,
        players: Players,
        spells: Filter,
        change: SpellCost,
    ) -> RuleChange {
        RuleChange {
            players,
            what: Governed::SpellCosts {
                spells,
                change,
                nth: Some(nth),
            },
            when: When::AsUsual,
        }
    }

    /// "This spell costs {1} less to cast for each [`count`]": a change to what casting a spell
    /// costs its caster, made by a static ability of the spell itself that works on the stack,
    /// as [`crate::Ability::affinity`] or [`crate::Ability::on_the_stack`] say. Its filter
    /// accepts every spell, since only the spell with the ability reads it.
    pub const fn costs_less_for_each(count: &'static Amount) -> RuleChange {
        RuleChange::spell_costs(Players::You, Filter::Any, SpellCost::LessBy(count))
    }
}
