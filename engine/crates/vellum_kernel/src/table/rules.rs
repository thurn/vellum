//! What the game table says of the rule changes its cards name (`crate::rule_changes`).
//!
//! Implements: none. Reads the rule change index the table builds.

use vellum_card::{Condition, KeyedGrants, RuleChange, Types};

use super::GameTable;
use crate::rule_changes::{RuleId, RuleKind, Rules};

impl GameTable {
    /// The rule change the game numbered `id`.
    #[inline]
    pub fn rule(&self, id: RuleId) -> &'static RuleChange {
        self.rule_changes.get(id)
    }

    /// The condition of the static ability that makes the rule change `id` for its own
    /// permanent, if it has one: its "as long as". Of a rule change for players, only a condition
    /// that whoever reads the permission must ask (`reads_as_asked`), or that of a cost to attack
    /// or block, which counts each permanent that makes it: the layers have applied any other.
    #[inline]
    pub fn rule_condition(&self, id: RuleId) -> Option<&'static Condition> {
        self.rule_changes.condition(id)
    }

    /// Whether abilities with different conditions make the rule change `id` for their own
    /// permanents, so that [`GameTable::rule_condition`] is not the condition of each.
    #[inline]
    pub fn rule_conditions_differ(&self, id: RuleId) -> bool {
        self.rule_changes.conditions_differ(id)
    }

    /// The number of `rule` in the game, if a card of it names that rule change
    /// ([`vellum_card::Ability::rule`]).
    #[inline]
    pub fn rule_id(&self, rule: &'static RuleChange) -> Option<RuleId> {
        self.rule_changes.id(rule)
    }

    /// The rule changes of `kind` the game's cards can make: what a check of that kind
    /// holds against the rule changes in force, in one AND.
    #[inline]
    pub fn rules_of(&self, kind: RuleKind) -> Rules {
        self.rule_changes.of_kind(kind)
    }

    /// The rule changes of `kind` that are about the permanents a filter accepts
    /// ([`vellum_card::Governed::group`]): empty, after one AND, in a game with no card that
    /// makes one.
    #[inline]
    pub fn group_rules_of(&self, kind: RuleKind) -> Rules {
        self.rules_of(kind).common(self.rule_changes.of_groups())
    }

    /// The keyword costs the cards of the game give spells ([`Governed::KeyedCost`]), which a
    /// cast names by number ([`vellum_card::Castings::with_keyed`]).
    ///
    /// [`Governed::KeyedCost`]: vellum_card::Governed::KeyedCost
    #[inline]
    pub fn keyed_grants(&self) -> &KeyedGrants {
        &self.rule_changes.keyed_grants
    }

    /// Whether some card of the game makes one of `changes` to a player.
    #[inline]
    pub fn changes_players(&self, changes: vellum_card::PlayerRules) -> bool {
        self.rule_changes.changes_players(changes)
    }

    /// Whether any card can change the number of land plays or where lands can be played from.
    #[inline]
    pub fn changes_land_plays(&self) -> bool {
        self.rule_changes.changes_land_plays()
    }

    /// Whether a rule for players a card of the game can make lets them look at or reveal the
    /// top card of their library ([`vellum_card::PlayerRules::LOOK_AT_TOP_OF_LIBRARY`],
    /// [`vellum_card::PlayerRules::TOP_CARD_REVEALED`]), so the engine marks those cards known
    /// as decisions are built.
    #[inline]
    pub fn looks_at_library_top(&self) -> bool {
        use vellum_card::PlayerRules;
        const TOP: PlayerRules =
            PlayerRules::LOOK_AT_TOP_OF_LIBRARY.union(PlayerRules::TOP_CARD_REVEALED);
        self.rule_changes.changes_players(TOP)
            || !self.rules_of(RuleKind::PlayOpponentLibraryTop).is_empty()
    }

    /// Whether a card of the game can let players look at their opponents' face-down creatures
    /// ([`vellum_card::PlayerRules::LOOK_AT_OPPONENTS_FACE_DOWN`]).
    #[inline]
    pub fn looks_at_face_down(&self) -> bool {
        use vellum_card::PlayerRules;
        self.rule_changes
            .changes_players(PlayerRules::LOOK_AT_OPPONENTS_FACE_DOWN)
    }

    /// Whether a card of the game lets a permanent's controller look at the face-down cards
    /// exiled with it ([`vellum_card::Governed::LookAtExiledWithThis`]).
    #[inline]
    pub fn looks_at_exiled_with_this(&self) -> bool {
        !self.rules_of(RuleKind::LookAtExiledWithThis).is_empty()
    }

    /// Whether a card of the game can have players play with their hands revealed
    /// ([`vellum_card::PlayerRules::HAND_REVEALED`]).
    #[inline]
    pub fn reveals_hands(&self) -> bool {
        self.rule_changes
            .changes_players(vellum_card::PlayerRules::HAND_REVEALED)
    }

    /// Whether a rule for players a card of the game can make lets them look at something any
    /// time: a library's top card ([`GameTable::looks_at_library_top`]), the face-down
    /// creatures of their opponents
    /// ([`vellum_card::PlayerRules::LOOK_AT_OPPONENTS_FACE_DOWN`]), a revealed hand
    /// ([`GameTable::reveals_hands`]), or the face-down cards exiled with a permanent
    /// ([`vellum_card::Governed::LookAtExiledWithThis`]). Or whether a permanent lets its controller
    /// play cards from outside the game, which they see among those they may play
    /// ([`Capability::OffersEachTurn`]).
    #[inline]
    pub fn looks_any_time(&self) -> bool {
        use vellum_card::PlayerRules;
        const LOOKS: PlayerRules = PlayerRules::LOOK_AT_TOP_OF_LIBRARY
            .union(PlayerRules::TOP_CARD_REVEALED)
            .union(PlayerRules::LOOK_AT_OPPONENTS_FACE_DOWN)
            .union(PlayerRules::HAND_REVEALED);
        self.rule_changes.changes_players(LOOKS)
            || !self.rules_of(RuleKind::PlayOpponentLibraryTop).is_empty()
            || !self.rules_of(RuleKind::LookAtExiledWithThis).is_empty()
            || self.can(super::Capability::OffersEachTurn)
    }

    /// The rule changes that govern casting every spell, whatever it is: a check of one of
    /// them in force reads no filter.
    #[inline]
    pub fn rules_of_every_spell(&self) -> Rules {
        self.rule_changes.of_every_spell()
    }

    /// The rule changes that keep creatures from attacking, of any kind
    /// ([`RuleKind::CantAttack`], [`RuleKind::CreaturesCantAttack`],
    /// [`RuleKind::CantAttackYou`]).
    #[inline]
    pub fn rules_restricting_attacks(&self) -> Rules {
        self.rule_changes.restricting_attacks()
    }

    /// The "can't attack you" changes that some card's resolved effect starts on "you".
    #[inline]
    pub fn rules_sheltering(&self) -> Rules {
        self.rule_changes.sheltering()
    }

    /// The rule changes that are about only the nth matching spell a player casts each turn
    /// ([`vellum_card::Governed::SpellCosts`], [`vellum_card::Governed::GrantFirstCastKeyword`]),
    /// whose matching spells are counted as they become cast ([`crate::State::count_matching`]).
    #[inline]
    pub fn rules_counting_spells(&self) -> Rules {
        self.rule_changes.counting_spells()
    }

    /// The rule changes that stop activating some abilities, of any kind
    /// ([`RuleKind::CantActivateNamed`], [`RuleKind::CantActivateFiltered`],
    /// [`RuleKind::CantActivateMana`], [`RuleKind::CantActivateNamedMana`]).
    #[inline]
    pub fn rules_prohibiting_activation(&self) -> Rules {
        self.rule_changes.prohibiting_activation()
    }

    /// The rule changes that stop activating the abilities of the permanents of some card types
    /// for each player, whose card types [`GameTable::locked_types`] gives.
    #[inline]
    pub fn rules_locking_types(&self) -> Rules {
        self.rule_changes.locking_types()
    }

    /// The card types of the permanents whose abilities the rule change `id` stops, if it is
    /// one of [`GameTable::rules_locking_types`]; none otherwise.
    #[inline]
    pub fn locked_types(&self, id: RuleId) -> Types {
        self.rule_changes.locked_types(id)
    }

    /// The rule changes that apply to players, which the layers find
    /// ([`RuleKind::of_players`]).
    #[inline]
    pub fn player_rules(&self) -> Rules {
        self.rule_changes.of_players()
    }
}
