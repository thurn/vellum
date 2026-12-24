//! [`RuleKind`]: the kinds of rule change the engine has code for, and which kind each rule
//! change a card says is.
//!
//! Implements: none. Classifies rule changes described by card definitions.

use vellum_card::{
    AbilitySources, Assigns, CostPart, Filter, Governed, GraveyardGrant, Named, Objects, Players,
    RuleChange, TriggerCause, When,
};
use vellum_card::{TurnStep, Zone};

use super::{
    Unchecked, of_a_permanent, of_a_spells_characteristics, of_ability_cost, of_casting, of_combat,
    of_cost, of_library_casts, of_targeting,
};

/// What the rules check a rule change at: the kinds of change the engine has code for,
/// each read where the rule it changes is applied.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RuleKind {
    /// Some players may cast some spells only when they could cast a sorcery (see [CR 307.1]).
    ///
    /// [CR 307.1]: https://yawgatog.com/resources/magic-rules/#R3071
    CastOnlyAsSorcery,
    /// Some players may cast some spells any time they could cast an instant, as though the spells
    /// had flash (see [CR 702.8a]).
    ///
    /// [CR 702.8a]: https://yawgatog.com/resources/magic-rules/#R7028a
    CastAsInstant,
    /// Some players can't cast some spells (see [CR 601.3]): "A player can begin to cast a spell
    /// only if a rule or effect allows that player to cast it and no rule or effect prohibits
    /// that player from casting it."
    ///
    /// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
    CantCast,
    /// The loyalty abilities of the permanent with the ability may be activated any time its
    /// controller could cast an instant. The usual timing is "during a main phase of their
    /// turn" (see [CR 606.3]).
    ///
    /// [CR 606.3]: https://yawgatog.com/resources/magic-rules/#R6063
    LoyaltyAsInstant,
    /// The creature with the ability, or the one a resolving effect targeted, can't be declared
    /// as a blocker (see [CR 509.1a]): "The defending player chooses which creatures they
    /// control, if any, will block."
    ///
    /// [CR 509.1a]: https://yawgatog.com/resources/magic-rules/#R5091a
    CantBlock,
    /// The creature with the ability can't be declared as an attacker, or only against a
    /// defending player who controls a permanent of a kind (see [CR 508.1c]): "The active player
    /// checks each creature they control to see whether it's affected by any restrictions
    /// (effects that say a creature can't attack, or that it can't attack unless some
    /// condition is met)."
    ///
    /// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
    CantAttack,
    /// Some players can't activate the activated abilities other than mana abilities of the
    /// sources with the card name the permanent that makes the change chose as it entered
    /// (see [CR 602.5]): "A player can't begin to activate an ability that's prohibited from
    /// being activated."
    ///
    /// [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
    CantActivateNamed,
    /// Some players can't activate the activated abilities other than mana abilities of the
    /// permanents a filter accepts, read for the controller of the permanent that makes the
    /// change (see [CR 602.5]): "A player can't begin to activate an ability that's prohibited
    /// from being activated."
    ///
    /// [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
    CantActivateFiltered,
    /// Some players can't activate any activated ability, mana abilities among them, of the
    /// permanents a filter accepts, as "Activated abilities of artifacts can't be activated."
    /// says (see [CR 602.5]). Kept apart from [`RuleKind::CantActivateFiltered`] so that
    /// finding mana sources, which every payment does, asks one set that is empty in a game
    /// whose cards stop no mana ability.
    ///
    /// [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
    CantActivateMana,
    /// The spell can't be countered (see [CR 701.6a]): "To counter a spell or ability means to
    /// cancel it, removing it from the stack." The mask for this kind includes both rules
    /// that apply to one spell and rules that apply to players' spells.
    ///
    /// [CR 701.6a]: https://yawgatog.com/resources/magic-rules/#R7016a
    CantBeCountered,
    /// What casting some spells costs some players changes (see [CR 601.2f]): "The total cost is
    /// the mana cost or alternative cost (as determined in rule 601.2b), plus all additional
    /// costs and cost increases, and minus all cost reductions." Asked of each permanent
    /// whose static ability makes one, with its condition, as the total cost is found.
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    SpellCost,
    /// Some players may cast some spells from a zone without paying their mana costs, an
    /// alternative cost (see [CR 118.9]): "An alternative cost is a cost listed in a spell's
    /// text, or applied to it from another effect, that its controller may pay rather than
    /// paying the spell's mana cost." Only a cost of no mana is checked.
    ///
    /// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
    AlternativeCost,
    /// The spells some players cast, or the cards in their hands, have a keyword that names
    /// another way to pay for them ([`Governed::KeyedCost`], [`Governed::GrantWarp`]), an alternative cost too (see [CR 118.9]). Its cost is one of
    /// the game's [`crate::GameTable::keyed_grants`].
    ///
    /// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
    KeyedCost,
    /// The spells some players cast have delve, convoke or improvise
    /// ([`Governed::GrantPayment`]), read as their total cost is paid (see CR 601.2h).
    GrantPayment,
    /// A change to some players themselves ([`vellum_card::PlayerRules`]): their life totals
    /// can't change (see [CR 119.8]), or they have protection from everything (see [CR 702.16j]). Each
    /// rule asked about reads which changes it makes.
    ///
    /// [CR 119.8]: https://yawgatog.com/resources/magic-rules/#R1198
    /// [CR 702.16j]: https://yawgatog.com/resources/magic-rules/#R70216j
    Player,
    /// The creature with this ability can block any number of attackers (see CR 509.1a).
    BlockAnyNumber,
    /// Damage can't be prevented (see CR 615.12).
    CantPreventDamage,
    /// The affected players skip a named step (see CR 500.11).
    SkipStep,
    /// The permanent with this ability, or one an effect names, stays tapped during its
    /// controller's untap step.
    StaysTapped,
    /// The affected player may spend mana as though it were mana of any color to activate
    /// abilities of permanents accepted by the rule's filter.
    SpendAsAnyColor,
    /// Each creature able to block the creature this is about must block it (see
    /// [CR 509.1c]): "The defending player checks each creature they control to see whether
    /// it's affected by any requirements (effects that say a creature must block, or that it
    /// must block if some condition is met)." About the creature with the ability, the one
    /// its Aura or Equipment is attached to, or one an effect names.
    ///
    /// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
    MustBlock,
    /// The creature this is about must be blocked if able (see [CR 509.1c]), a requirement
    /// obeyed when one or more creatures block it.
    ///
    /// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
    MustBeBlocked,
    /// The creature this is about attacks each combat if able, or attacks some players this
    /// turn if able ([`Governed::AttacksPlayerIfAble`]) (see [CR 508.1d]): "The active
    /// player checks each creature they control to see whether it's affected by any
    /// requirements (effects that say a creature attacks if able, or that it attacks if some
    /// condition is met)."
    ///
    /// [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
    MustAttack,
    /// The creature this is about can't attack alone, block alone, or either (see
    /// [CR 508.1c], see [CR 509.1b]): restrictions on a declaration in which it is the only
    /// creature.
    ///
    /// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
    /// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
    Alone,
    /// No more than a number of creatures can attack, or block, each combat (see [CR 508.1c],
    /// see [CR 509.1b]). A rule of every player, kept with the other players' rules.
    ///
    /// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
    /// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
    CombatLimit,
    /// Creatures can't attack the players this applies to unless their controller pays a cost
    /// for each (see [CR 508.1h]): "If any of the chosen creatures require paying costs to
    /// attack, or if any optional costs to attack were chosen, the active player determines
    /// the total cost to attack." A rule of the defending player.
    ///
    /// [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
    AttackCost,
    /// Each attacker assigned to this blocker must pass its filter (see [CR 509.1b]).
    ///
    /// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
    BlocksOnly,
    /// The players this applies to may play more lands each turn (see [CR 305.2]): "A player
    /// can normally play one land during their turn; however, continuous effects may increase
    /// this number." Each permanent that makes one adds its number.
    ///
    /// [CR 305.2]: https://yawgatog.com/resources/magic-rules/#R3052
    ExtraLandPlays,
    /// The creature this is about is goaded (see [CR 701.15b]): it "attacks each combat if
    /// able and attacks a player other than the controller of the permanent, spell, or
    /// ability that caused it to be goaded if able". Only an effect starts it, once for each
    /// player who goads the creature ([`crate::State::goaders`]).
    ///
    /// [CR 701.15b]: https://yawgatog.com/resources/magic-rules/#R70115b
    Goaded,
    /// The creatures a filter accepts, read for the controller of the permanent with the
    /// ability, can't be declared as attackers, as "Creatures you control can't attack." says
    /// (see [CR 508.1c]): "The active player checks each creature they control to see whether
    /// it's affected by any restrictions". Asked of each permanent whose static ability makes
    /// it, not of the creature, so a game with none asks nothing more of a creature than
    /// [`RuleKind::CantAttack`] does.
    ///
    /// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
    CreaturesCantAttack,
    /// The creatures a filter accepts can't attack the controller of the permanent with the
    /// ability, nor a planeswalker that player controls (see [CR 508.1c]): "The active player
    /// checks each creature they control to see whether it's affected by any restrictions". The
    /// declaration of attackers asks it of each creature and each player it could attack.
    ///
    /// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
    CantAttackYou,
    /// Some players can't cast the spells with the card name the permanent that makes the
    /// change chose as it entered (see [CR 601.3]): "A player can begin to cast a spell only if
    /// a rule or effect allows that player to cast it and no rule or effect prohibits that
    /// player from casting it."
    ///
    /// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
    CantCastNamed,
    /// The players this applies to may play land cards from their graveyard or the top of
    /// their library, as the rule's zone says (see [CR 116.2a]): "To play a land, a player
    /// puts that land onto the battlefield from the zone it was in (usually that player's
    /// hand)."
    ///
    /// [CR 116.2a]: https://yawgatog.com/resources/magic-rules/#R1162a
    PlayLandsFrom,
    /// Spells controlled by an affected player can't be countered, nor abilities if the rule
    /// is [`Governed::CounterAny`] (see CR 701.6a).
    SpellsCantBeCountered,
    /// Some players can't cast matching spells from particular zones (see CR 601.3).
    CantCastFromZone,
    /// Matching cards can't enter the battlefield from particular zones (see CR 101.2).
    CantEnterFromZone,
    /// Per-turn spell limits for affected players.
    SpellCap,
    /// The subset of spell costs paid once per spell the caster already cast this turn.
    SpellCountTax,
    /// The players this applies to may cast the top card of their library if the rule's
    /// filter accepts the spell (see [CR 601.3]): "A player can begin to cast a spell only if
    /// a rule or effect allows that player to cast it".
    ///
    /// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
    CastFromLibraryTop,
    /// The creature this is about can't be blocked (see [CR 509.1b]): "The defending player
    /// checks each creature they control to see whether it's affected by any restrictions".
    ///
    /// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
    BeBlocked,
    /// What activating some sources' abilities costs changes ([`vellum_card::AbilityCost`]).
    AbilityCost,
    /// The creatures this is about can be blocked only by the creatures a filter accepts or
    /// refuses, only by enough or few enough creatures, or by no creature with greater power
    /// (see [CR 509.1b]): "The defending player checks each creature they control to see
    /// whether it's affected by any restrictions (effects that say a creature can't block, or
    /// that it can't block unless some condition is met). If any restrictions are being
    /// disobeyed, the declaration of blockers is illegal."
    ///
    /// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
    BlockedBy,
    /// The creatures this is about can attack as though they didn't have defender (see
    /// [CR 702.3b]): "A creature with defender can't attack." Asked of the creature, and of
    /// permanents or emblems whose static ability says it of a filter of creatures.
    ///
    /// [CR 702.3b]: https://yawgatog.com/resources/magic-rules/#R7023b
    IgnoresDefender,
    /// The permanent this is about may stay tapped: its controller chooses whether it untaps
    /// during their untap step (see CR 502.3), as "You may choose not to untap this artifact
    /// during your untap step." says.
    MayStayTapped,
    /// Some players' maximum hand size is a number other than seven, or changes by a number
    /// (see CR 402.2).
    MaximumHandSize,
    /// The creatures this is about assign combat damage equal to their toughness, assign none,
    /// or may assign it as though they weren't blocked, rather than as usual (see [CR 510.1a]): "Each
    /// attacking creature and each blocking creature assigns combat damage equal to its
    /// power." Asked of the creature, and of the permanents that say it of the creatures a
    /// filter accepts ("Each creature assigns combat damage equal to its toughness rather than
    /// its power.").
    ///
    /// [CR 510.1a]: https://yawgatog.com/resources/magic-rules/#R5101a
    AssignsCombatDamage,
    /// The creature this is about blocks one attacker if able (see [CR 509.1c]): "The
    /// defending player checks each creature they control to see whether it's affected by any
    /// requirements (effects that say a creature must block, or that it must block if some
    /// condition is met)." Only a resolving effect starts it, about the blocker and the
    /// attacker together ([`crate::state::Continuous::RuleWith`]).
    ///
    /// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
    BlocksIfAble,
    /// The legend rule doesn't apply to the permanents a filter accepts, read for the
    /// controller of the permanent with the ability (see [CR 704.5j]): "If two or more legendary
    /// permanents with the same name are controlled by the same player, that player chooses one
    /// of them, and the rest are put into their owners' graveyards."
    ///
    /// [CR 704.5j]: https://yawgatog.com/resources/magic-rules/#R7045j
    NoLegendRule,
    /// The damage marked on the permanent with the ability stays in cleanup steps (see
    /// CR 514.2).
    KeepsDamage,
    /// The permanents this is about untap during some other players' untap steps too (see
    /// CR 502.3). Asked of the permanents that say it as each untap step begins.
    UntapsInOthersStep,
    /// The triggered abilities of the permanents a filter accepts trigger an additional time
    /// (see [CR 603.2d]): "determine how many times it should trigger, then that ability
    /// triggers that many times." Asked of the permanents that say it as an ability triggers.
    ///
    /// [CR 603.2d]: https://yawgatog.com/resources/magic-rules/#R6032d
    TriggersAgain,
    /// The controller of the permanent this is on may cast the cards it exiled (see
    /// [CR 601.3]): "A player can begin to cast a spell only if a rule or effect allows that
    /// player to cast it". Asked of the permanents that say it.
    ///
    /// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
    CastExiledWithThis,
    /// The creatures a filter accepts attack each combat if able, and attack a player other
    /// than the player this applies to if able (see [CR 508.1d]): "The active player checks
    /// each creature they control to see whether it's affected by any requirements". Only a
    /// resolving effect starts it, on that player, and the declaration of attackers finds
    /// the creatures ([`Governed::AttacksOthersIfAble`]).
    ///
    /// [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
    AttacksOthers,
    /// The creatures a filter accepts station permanents using their toughness rather than their
    /// power (see [CR 702.184c]). Asked of the permanents that say it as a station ability
    /// resolves.
    ///
    /// [CR 702.184c]: https://yawgatog.com/resources/magic-rules/#R702184c
    StationsWith,
    /// The players this applies to may cast the cards in their graveyard that the rule's filter
    /// accepts (see [CR 601.3]): "A player can begin to cast a spell only if a rule or effect
    /// allows that player to cast it".
    ///
    /// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
    CastFromGraveyard,
    /// The creature with the ability saddles Mounts and crews Vehicles with an amount other than
    /// its power (see [CR 702.122a]). Asked of each creature as a saddle or a crew cost counts it.
    ///
    /// [CR 702.122a]: https://yawgatog.com/resources/magic-rules/#R702122a
    CrewsWith,
    /// The permanent with the ability can't be sacrificed (see [CR 101.2]): "the "can't" effect
    /// takes precedence." Asked of a permanent wherever one is offered or taken for a sacrifice.
    ///
    /// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
    CantBeSacrificed,
    /// The Aura with the ability has umbra armor (see [CR 702.89a]): it is destroyed in place of
    /// the permanent it enchants. Asked of each Aura attached to a permanent about to be
    /// destroyed.
    ///
    /// [CR 702.89a]: https://yawgatog.com/resources/magic-rules/#R70289a
    UmbraArmor,
    /// Some players untap no more than a number of the permanents a filter accepts during their
    /// untap steps (see CR 502.3). Asked of the permanents that say it as an untap step begins.
    UntapLimit,
    /// What the permanent with the ability is attached to can't be turned face up (see
    /// [CR 101.2]): "the "can't" effect takes precedence." Asked of a face-down permanent
    /// wherever the special action is offered or an effect would turn it up.
    ///
    /// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
    CantTurnFaceUp,
    /// The permanents a filter accepts can be the targets of the spells and abilities of the
    /// controller of the permanent that says it, as though they didn't have hexproof (see
    /// [CR 702.11b]). Asked of the permanents that say it as a hexproof permanent is refused as
    /// a target.
    ///
    /// [CR 702.11b]: https://yawgatog.com/resources/magic-rules/#R70211b
    IgnoresHexproof,
    /// The ward abilities of the permanents a filter accepts don't trigger (see [CR 702.21a]).
    /// Asked of the permanents that say it as a ward ability would trigger.
    ///
    /// [CR 702.21a]: https://yawgatog.com/resources/magic-rules/#R70221a
    WardNeverTriggers,
}

impl RuleKind {
    pub(super) const fn index(self) -> usize {
        self as usize
    }

    pub(super) const COUNT: usize = Self::WardNeverTriggers as usize + 1;

    /// The kind of change `rule` is, or the part of it no code reads.
    #[allow(
        clippy::too_many_lines,
        reason = "every pair of change and time is classified explicitly"
    )]
    pub fn of(rule: &RuleChange) -> Result<RuleKind, Unchecked> {
        let for_controller = |kind| {
            if matches!(rule.players, Players::You) {
                Ok(kind)
            } else {
                Err(Unchecked::Players)
            }
        };
        let supported_players = matches!(
            rule.players,
            Players::You | Players::EachOpponent | Players::EachPlayer
        );
        let for_players = |kind| {
            if supported_players {
                Ok(kind)
            } else {
                Err(Unchecked::Players)
            }
        };
        match (rule.what, rule.when) {
            (Governed::CastFromZone { zones, spells }, When::Never) if !zones.is_empty() => {
                if !of_a_spells_characteristics(spells) {
                    return Err(Unchecked::Filter);
                }
                for_players(RuleKind::CantCastFromZone)
            }
            (Governed::EnterFromZone { from, .. }, When::Never) if !from.is_empty() => {
                for_players(RuleKind::CantEnterFromZone)
            }
            (Governed::SpellCap { spells, limit }, When::Never) => {
                if spells == Filter::Any
                    || matches!(spells, Filter::Not(&Filter::Types(types))
                        if types == vellum_card::Types::CREATURE && limit <= 1)
                {
                    for_players(RuleKind::SpellCap)
                } else {
                    Err(Unchecked::Filter)
                }
            }
            (Governed::CastSpells(filter), when) => of_casting(filter, when, supported_players),
            (Governed::SpellCosts { spells, .. }, When::AsUsual)
            | (Governed::AlternativeCost { spells, .. }, When::AsUsual | When::AsInstant) => {
                of_cost(rule.what, spells).and_then(for_players)
            }
            (
                Governed::KeyedCost { spells, .. } | Governed::GrantWarp { cards: spells, .. },
                When::AsUsual,
            ) => {
                if !of_a_spells_characteristics(spells) {
                    return Err(Unchecked::Filter);
                }
                for_players(RuleKind::KeyedCost)
            }
            (Governed::GrantPayment { spells, .. }, When::AsUsual) => {
                if !of_a_spells_characteristics(spells) {
                    return Err(Unchecked::Filter);
                }
                for_players(RuleKind::GrantPayment)
            }
            // Only its controller activates a permanent's abilities (see CR 606.3), so the
            // change is asked of the permanent, and is for "you" or for nobody.
            (Governed::ActivateLoyaltyAbilities(Objects::This), When::AsInstant) => {
                for_controller(RuleKind::LoyaltyAsInstant)
            }
            // Its controller declares the block (see CR 509.1a), so the change is asked of the
            // creature, or of the Aura or Equipment attached to it ("Enchanted creature can't
            // block."), or of the creature an effect names as it resolves ("Target creature
            // can't block this turn."), and is for "you" or for nobody.
            (
                Governed::Block(Objects::This | Objects::AttachedTo | Objects::Target(_)),
                When::Never,
            ) => for_controller(RuleKind::CantBlock),
            // "This creature can't attack or block." and an Aura's "Enchanted creature can't
            // attack or block.": a ban on attacking that the table also lists with the bans on
            // blocking (`RuleChanges::number`), asked of the creature itself or of the Aura or
            // Equipment attached to it, and for "you" or for nobody.
            (Governed::AttackOrBlock(Objects::This | Objects::AttachedTo), When::Never) => {
                for_controller(RuleKind::CantAttack)
            }
            // "This creature doesn't untap during your untap step" as a static ability, and
            // "That creature doesn't untap during its controller's untap step for as long as
            // ..." as a resolved effect on each permanent it names.
            (Governed::UntapInUntapStep(_), When::Never) => for_controller(RuleKind::StaysTapped),
            // "You may choose not to untap this artifact during your untap step": the active
            // player chooses for the permanents they control (see CR 502.3), so the change is
            // asked of the permanent itself, and is for "you" or for nobody.
            (Governed::UntapInUntapStep(Objects::This), When::Optionally) => {
                for_controller(RuleKind::MayStayTapped)
            }
            // "Damage isn't removed from this creature during cleanup steps": asked of the
            // permanent itself, whoever's turn it is.
            (Governed::RemoveDamageInCleanup(Objects::This), When::Never) => {
                for_controller(RuleKind::KeepsDamage)
            }
            // "This token can't be sacrificed": asked of the permanent itself wherever one is
            // offered or taken for a sacrifice, and is for "you" or for nobody.
            (Governed::BeSacrificed(Objects::This), When::Never) => {
                for_controller(RuleKind::CantBeSacrificed)
            }
            // "Umbra armor": asked of the Aura itself as what it enchants would be destroyed.
            (Governed::UmbraArmor(Objects::This), When::AsUsual) => {
                for_controller(RuleKind::UmbraArmor)
            }
            // "Players can't untap more than one nonbasic land during their untap steps": the
            // filter is of permanents on the battlefield, read for the controller of the one
            // that says it.
            (Governed::UntapAtMost { permanents, limit }, When::Never) if limit > 0 => {
                if !of_a_permanent(permanents) {
                    return Err(Unchecked::Filter);
                }
                for_players(RuleKind::UntapLimit)
            }
            // "As long as enchanted creature is face down, it can't be turned face up": asked of
            // the Aura on the permanent, and is for "you" or for nobody.
            (Governed::TurnFaceUp(Objects::AttachedTo), When::Never) => {
                for_controller(RuleKind::CantTurnFaceUp)
            }
            // "The legend rule doesn't apply to Spiders you control": of the permanents a filter
            // accepts on the battlefield, read for the controller of the one that says it.
            (
                Governed::LegendRule(Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                }),
                When::Never,
            ) => {
                if filter.needs_a_resolution() || filter.reads_source_power() {
                    return Err(Unchecked::Filter);
                }
                for_controller(RuleKind::NoLegendRule)
            }
            // "Each creature you control ... stations permanents using its toughness": of a
            // creature that may have left by the time the ability resolves.
            (
                Governed::StationsWith {
                    creatures:
                        Objects::All {
                            zone: Zone::Battlefield,
                            filter,
                        },
                    by: Assigns::Toughness,
                },
                When::AsUsual,
            ) => {
                if !filter.reads_last_known_row() {
                    return Err(Unchecked::Filter);
                }
                for_controller(RuleKind::StationsWith)
            }
            // "This creature saddles Mounts and crews Vehicles as though its power were 2 greater":
            // its controller pays the cost, so the change is asked of the creature itself.
            (
                Governed::CrewsWith {
                    creatures: Objects::This,
                    ..
                },
                When::AsUsual,
            ) => for_controller(RuleKind::CrewsWith),
            // "Untap this artifact during each other player's untap step": of the permanent itself
            // or of the permanents a filter accepts, read for its controller.
            (
                Governed::UntapDuringUntapStepOf {
                    objects:
                        Objects::This
                        | Objects::All {
                            zone: Zone::Battlefield,
                            ..
                        },
                    players: Players::EachOpponent,
                },
                When::AsUsual,
            ) => for_controller(RuleKind::UntapsInOthersStep),
            // "If a triggered ability of an Ally you control triggers, ...": each filter is of a
            // permanent, read for the controller of the one that says it.
            (Governed::TriggersAgain { sources, cause }, When::AsUsual) => {
                let entering = match cause {
                    TriggerCause::PermanentEntering(filter) => Some(filter),
                    TriggerCause::Any
                    | TriggerCause::CreatureDying
                    | TriggerCause::CreatureAttacking => None,
                };
                if !(sources.filter().into_iter().chain(entering))
                    .all(|&filter| of_a_permanent(filter))
                {
                    return Err(Unchecked::Filter);
                }
                for_controller(RuleKind::TriggersAgain)
            }
            (Governed::CastExiledWithThis { .. }, When::AsUsual) => {
                for_controller(RuleKind::CastExiledWithThis)
            }
            (Governed::BlockAnyNumber(Objects::This), When::AsUsual) => {
                for_controller(RuleKind::BlockAnyNumber)
            }
            // Its controller declares the attack (see CR 508.1a), so the change is asked of the
            // creature, and is for "you" or for nobody.
            (
                Governed::Attack {
                    attackers: Objects::This,
                    ..
                }
                | Governed::Attack {
                    attackers: Objects::Target(_) | Objects::AttachedTo,
                    unless_defender_controls: None,
                },
                When::Never,
            ) => for_controller(RuleKind::CantAttack),
            // "Creatures you control can't attack": the filter says whose creatures, read for
            // the controller of the permanent with the ability, so the change is for "you".
            (
                Governed::Attack {
                    attackers:
                        Objects::All {
                            zone: Zone::Battlefield,
                            ..
                        },
                    unless_defender_controls: None,
                },
                When::Never,
            ) => for_controller(RuleKind::CreaturesCantAttack),
            // "Each creature that's enchanted by an Aura you control can't attack you or
            // planeswalkers you control": the filter is read for the player protected.
            (
                Governed::AttackYouOrYourPlaneswalkers(Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                }),
                When::Never,
            ) => {
                if !of_a_permanent(filter) {
                    return Err(Unchecked::Filter);
                }
                for_controller(RuleKind::CantAttackYou)
            }
            (
                Governed::ActivateAbilities {
                    sources: AbilitySources::Named(Named::Chosen),
                    mana_abilities: false,
                },
                When::Never,
            ) => for_players(RuleKind::CantActivateNamed),
            // The permanents a filter accepts: with their mana abilities, which finding mana
            // sources asks of its own kind, or without.
            (
                Governed::ActivateAbilities {
                    sources: AbilitySources::Matching(filter),
                    mana_abilities,
                },
                When::Never,
            ) => {
                if !of_a_permanent(filter) {
                    return Err(Unchecked::Filter);
                }
                for_players(if mana_abilities {
                    RuleKind::CantActivateMana
                } else {
                    RuleKind::CantActivateFiltered
                })
            }
            // "Its activated abilities can't be activated", of the permanent an Aura is attached
            // to: read, as a filter is, of the permanent that makes the change.
            (
                Governed::ActivateAbilities {
                    sources: AbilitySources::AttachedTo,
                    mana_abilities,
                },
                When::Never,
            ) => for_players(if mana_abilities {
                RuleKind::CantActivateMana
            } else {
                RuleKind::CantActivateFiltered
            }),
            (Governed::AbilityCosts(cost), when) => {
                of_ability_cost(cost, when).and_then(for_players)
            }
            (Governed::CastNamed(Named::Chosen), When::Never) => {
                for_players(RuleKind::CantCastNamed)
            }
            // Whoever would counter it, the change is asked of the spell, and is for every
            // player or for nobody.
            (Governed::Counter(Objects::This), When::Never) => {
                if matches!(rule.players, Players::EachPlayer) {
                    Ok(RuleKind::CantBeCountered)
                } else {
                    Err(Unchecked::Players)
                }
            }
            (
                Governed::Counter(Objects::All {
                    zone: Zone::Stack,
                    filter,
                }),
                When::Never,
            ) => {
                if !of_a_spells_characteristics(filter) {
                    return Err(Unchecked::Filter);
                }
                for_players(RuleKind::SpellsCantBeCountered)
            }
            (Governed::CounterAny, When::Never) => for_players(RuleKind::SpellsCantBeCountered),
            (Governed::PreventDamage { .. }, When::Never)
                if matches!(rule.players, Players::EachPlayer) =>
            {
                Ok(RuleKind::CantPreventDamage)
            }
            // A resolving effect may also change a rule for the player it targets or the one an
            // event named: "Target player can't gain life for the rest of the game", "that
            // player can't gain life for the rest of the game".
            (Governed::Player(_), When::AsUsual)
                if supported_players
                    || matches!(rule.players, Players::Target(_) | Players::ThatPlayer) =>
            {
                Ok(RuleKind::Player)
            }
            // "Enchanted player can't gain life.": of the player the Aura is attached to now,
            // which only its static ability says (`number_for`).
            (Governed::Player(_), When::AsUsual) if matches!(rule.players, Players::Enchanted) => {
                Ok(RuleKind::Player)
            }
            (Governed::IgnoreHexproof(_) | Governed::TriggerWard(_), _) => {
                of_targeting(rule.what, rule.when).and_then(for_controller)
            }
            (
                Governed::MustBlock(_)
                | Governed::MustBeBlocked(_)
                | Governed::BeBlocked(_)
                | Governed::BlockedBy { .. }
                | Governed::BlocksOnly { .. }
                | Governed::BlocksIfAble { .. }
                | Governed::AttackDespiteDefender(_)
                | Governed::AssignsCombatDamage { .. }
                | Governed::MustAttack(_)
                | Governed::AttacksPlayerIfAble(_)
                | Governed::AttacksOthersIfAble(_)
                | Governed::Goaded
                | Governed::Alone { .. }
                | Governed::CombatLimit { .. }
                | Governed::AttackCost(_),
                _,
            ) => of_combat(rule),
            (
                Governed::TakeStep(TurnStep::Untap | TurnStep::Upkeep | TurnStep::Draw),
                When::Never,
            ) => for_players(RuleKind::SkipStep),
            (Governed::SpendAsAnyColor(_), When::AsUsual) => {
                for_controller(RuleKind::SpendAsAnyColor)
            }
            (Governed::MaximumHandSize(_), When::AsUsual) => for_players(RuleKind::MaximumHandSize),
            (Governed::ExtraLandPlays(n), When::AsUsual) if n > 0 => {
                for_players(RuleKind::ExtraLandPlays)
            }
            (Governed::PlayLandsFrom(Zone::Graveyard | Zone::Library), When::AsUsual) => {
                for_players(RuleKind::PlayLandsFrom)
            }
            (Governed::CastFromLibraryTop { spells, .. }, When::AsUsual) => {
                if !of_library_casts(spells) {
                    return Err(Unchecked::Filter);
                }
                for_players(RuleKind::CastFromLibraryTop)
            }
            // Life is paid as the spell becomes cast, and forage with the spell's other parts.
            (Governed::CastFromGraveyard { spells, parts, .. }, When::AsUsual) => {
                if !of_a_spells_characteristics(spells) {
                    return Err(Unchecked::Filter);
                }
                let forage = matches!(parts, [part] if part.is_forage()
                    && part.alternatives().len() == usize::from(GraveyardGrant::MOST_WAYS));
                if !matches!(parts, [] | [CostPart::Life(_)]) && !forage {
                    return Err(Unchecked::Rule);
                }
                for_players(RuleKind::CastFromGraveyard)
            }
            // A change to players said with a time, other permanents' loyalty abilities, attacks
            // or blocks, a restriction to the timing the rules have already, a change to when a
            // creature attacks or blocks, mana abilities or the timing of named sources'
            // abilities, countering spells other than the one it is on, a change to what a spell
            // costs said with a change to when it is cast.
            (
                Governed::ActivateLoyaltyAbilities(_)
                | Governed::Block(_)
                | Governed::UntapInUntapStep(_)
                | Governed::BlockAnyNumber(_)
                | Governed::Attack { .. }
                | Governed::AttackOrBlock(_)
                | Governed::AttackYouOrYourPlaneswalkers(_)
                | Governed::ActivateAbilities { .. }
                | Governed::CastNamed(_)
                | Governed::CastFromZone { .. }
                | Governed::EnterFromZone { .. }
                | Governed::SpellCap { .. }
                | Governed::Counter(_)
                | Governed::SpellCosts { .. }
                | Governed::AlternativeCost { .. }
                | Governed::GrantWarp { .. }
                | Governed::KeyedCost { .. }
                | Governed::GrantPayment { .. }
                | Governed::Player(_)
                | Governed::CounterAny
                | Governed::PreventDamage { .. }
                | Governed::TakeStep(_)
                | Governed::MaximumHandSize(_)
                | Governed::ExtraLandPlays(_)
                | Governed::PlayLandsFrom(_)
                | Governed::UntapDuringUntapStepOf { .. }
                | Governed::TriggersAgain { .. }
                | Governed::CastExiledWithThis { .. }
                | Governed::CastFromLibraryTop { .. }
                | Governed::CastFromGraveyard { .. }
                | Governed::SpendAsAnyColor(_)
                | Governed::LegendRule(_)
                | Governed::RemoveDamageInCleanup(_)
                | Governed::BeSacrificed(_)
                | Governed::UmbraArmor(_)
                | Governed::UntapAtMost { .. }
                | Governed::TurnFaceUp(_)
                | Governed::StationsWith { .. }
                | Governed::CrewsWith { .. },
                _,
            ) => Err(Unchecked::Rule),
        }
    }
}
