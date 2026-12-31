//! The rule changes a game's cards can make, numbered (the crate's contract, "Static rule
//! changes").
//!
//! See [CR 613.11](https://yawgatog.com/resources/magic-rules/#R61311): "Some continuous effects affect
//! game rules rather than objects." A card says one as data (`vellum_card`'s [`RuleChange`]), and
//! any number of cards may say any number of them, so a game numbers those its own cards name
//! ([`RuleId`]) as its table is built. A set of them is then one word ([`Rules`]), an entry of the
//! Effects store holds one in a byte, and the table keeps the set of each kind the rules check
//! ([`RuleKind`]): whether a change of a kind is in force for a player is one AND, and only when
//! one is does a check read what it says.
//!
//! Implements: none. Classifies and indexes rule changes described by card definitions.

use vellum_card::{
    AbilityKind, AbilitySources, AddedGrant, CardDef, Condition, Effect, Face, Filter, Governed,
    KeyedGrants, Players, RuleChange, When,
};

mod activation;
mod classify;
mod company;
mod devotion;
mod grants;
mod graveyard;
mod kinds;
mod land_plays;
mod number;
mod permanents;
mod set;
mod skipping;
mod spell;
mod spell_cap;
mod targeting;
mod unchecked;
mod votes;
pub(crate) use number::{bans_regenerating_a_group, number};
use permanents::of_permanents;
pub use set::{RuleId, Rules};
use spell::{
    of_a_cause, of_a_spell_whatever_x, of_a_spells_characteristics, of_ability_cost,
    of_cast_zone_and_characteristics, of_casting, of_cost, of_library_casts,
    of_library_casts_or_the_chosen_type, of_owner_and_characteristics,
};
use targeting::{bans_loyalty, of_targeting};
pub use unchecked::Unchecked;

mod kind;
pub use kind::RuleKind;

/// The rule changes the cards of one game name, numbered, and the set of each kind.
#[derive(Clone, Debug)]
pub(crate) struct RuleChanges {
    list: Vec<&'static RuleChange>,
    /// The keyword costs they give spells ([`Governed::KeyedCost`]) and cards in a hand
    /// ([`Governed::GrantWarp`]), each once.
    pub(crate) keyed_grants: KeyedGrants,
    of_kind: [Rules; RuleKind::COUNT],
    /// Those that govern casting every spell, whatever it is.
    of_every_spell: Rules,
    /// Those of a kind that applies to players ([`RuleKind::of_players`]).
    of_players: Rules,
    /// Every kind of attack prohibition, so declaring attackers can test one set.
    restricting_attacks: Rules,
    /// The "can't attack you" changes that a resolved effect starts on the player it protects.
    sheltering: Rules,
    /// Whether any card can change the number of land plays or where lands can be played from.
    pub(crate) changes_land_plays: bool,
    /// All kinds of activation prohibition, so listing activations can test one set.
    prohibiting_activation: Rules,
    /// Those about the cost of only the nth matching spell a player casts each turn, so that the matching spells are counted ([`crate::trackers::Tallies::matching`]).
    counting_spells: Rules,
    /// Those that stop activating the abilities of the permanents of some card types for each
    /// player, as "Activated abilities of artifacts can't be activated." does, and the card
    /// types of each, by number: read without finding the permanents that make them.
    locking_types: Rules,
    locked_types: Vec<vellum_card::Types>,
    /// Those about the permanents a filter accepts ([`Governed::group`]).
    of_groups: Rules,
    /// Whether choosing X can change a spell's total cost or make the cast illegal.
    pub(crate) changes_x_options: bool,
    /// Everything a change to players themselves may do in this game, all the cards' together: so
    /// a reader of one that no card makes tests a bit
    /// ([`crate::GameTable::looks_at_library_top`]).
    for_players: vellum_card::PlayerRules,
    /// For each, the condition of the static ability that makes it for its own permanent,
    /// if it has one ([`RuleChanges::keep_condition`]).
    conditions: Vec<Option<&'static Condition>>,
    /// Those that static abilities make for their own permanents on different conditions,
    /// whose conditions are read of the ability and not by number.
    differing_conditions: Rules,
}

impl Default for RuleChanges {
    fn default() -> Self {
        Self {
            list: Vec::new(),
            of_kind: [Rules::NONE; RuleKind::COUNT],
            of_every_spell: Rules::NONE,
            of_players: Rules::NONE,
            restricting_attacks: Rules::NONE,
            sheltering: Rules::NONE,
            changes_land_plays: false,
            prohibiting_activation: Rules::NONE,
            counting_spells: Rules::NONE,
            locking_types: Rules::NONE,
            locked_types: Vec::new(),
            of_groups: Rules::NONE,
            changes_x_options: false,
            for_players: vellum_card::PlayerRules::default(),
            conditions: Vec::new(),
            differing_conditions: Rules::NONE,
            keyed_grants: KeyedGrants::NONE,
        }
    }
}

/// Whether `rule`, a change of `kind`, says how many lands a player may play, lets them play
/// lands from another zone than their hand, or stops them from playing cards from a zone.
fn plays_lands(rule: &RuleChange, kind: RuleKind) -> bool {
    matches!(
        kind,
        RuleKind::ExtraLandPlays
            | RuleKind::CantPlayLands
            | RuleKind::CantPlayLandsNamed
            | RuleKind::PlayLandsFrom
            | RuleKind::PlayFromExile
            | RuleKind::PlayOpponentLibraryTop
            | RuleKind::PlayFromHandOf
            | RuleKind::PlaysOtherGraveyards
    ) || matches!(
        rule.what,
        Governed::CastExiledWithThis { lands: true, .. }
            | Governed::PlayExiledFreeOnceOnYourTurn
            | Governed::PlayLinkedOneSpellPerTurn
            | Governed::PlayExiledWithThis
            | Governed::PlayExiledWithThisForLess(_)
            | Governed::PlayOneExiledWithThis
            | Governed::PlayOwnedExiledWithThis
            | Governed::PlayOwnExiledWithThis
            | Governed::PlayOwnExiledThisTurn
            | Governed::LinkedPlayOnOwnTurn
            | Governed::PlayFromLibraryTopOnceEachTurn { .. }
            | Governed::PlayFromZone { .. }
    )
}

impl RuleChanges {
    /// Whether some card of the game makes one of `changes` to a player.
    #[inline]
    pub(crate) fn changes_players(&self, changes: vellum_card::PlayerRules) -> bool {
        self.for_players.intersects(changes)
    }

    /// Whether some card of the game gives cards madness ([`Governed::GrantMadness`]).
    pub(crate) fn gives_madness(&self) -> bool {
        !self.of_kind(RuleKind::GrantMadness).is_empty()
    }

    /// Registers in the game's keyed grants the jump-start and the beam me up that `ability` gives
    /// cards in a graveyard ([`vellum_card::Modification::GrantJumpStart`],
    /// [`vellum_card::Modification::GrantBeamMeUp`]), the flashback for a cost with colored mana
    /// it gives them ([`vellum_card::FlashbackCost::Mana`]), and the miracle it gives cards in a
    /// hand ([`vellum_card::Modification::GrantMiracle`]).
    pub(crate) fn add_card_keyword_grants(
        &mut self,
        ability: &vellum_card::Ability,
    ) -> Result<(), Unchecked> {
        use vellum_card::{Effect, FlashbackCost, GraveyardKeyword, KeyedGrant, Modification};
        let mut add = |modification: &Modification| -> Result<(), Unchecked> {
            let grant = if let Modification::GrantJumpStart = modification {
                KeyedGrant::JUMP_START
            } else if let Modification::GrantBeamMeUp { exclude_source } = modification {
                KeyedGrant::beam_me_up(*exclude_source)
            } else if let Some(escape) = KeyedGrant::of_escape(modification) {
                escape
            } else if let Modification::GrantFlashback {
                cost: FlashbackCost::Mana(cost),
            } = modification
            {
                KeyedGrant::flashback(*cost)
            } else if let Modification::GrantMiracle(cost) = modification {
                KeyedGrant::miracle(*cost)
            } else if let Modification::GrantMiracleReduced(less) = modification {
                KeyedGrant::miracle_reduced(*less)
            } else {
                return Ok(());
            };
            if !self.keyed_grants.add(grant) {
                return Err(Unchecked::KeyedGrants);
            }
            Ok(())
        };
        for modification in ability.layer().iter().flat_map(|spec| spec.modifications) {
            add(modification)?;
        }
        let mut grants_jump_start = false;
        for effect in ability.data_effects() {
            grants_jump_start |= effect.any(&|e| {
                matches!(
                    e,
                    Effect::Modify { modifications, .. }
                        if modifications.contains(&Modification::GrantJumpStart)
                )
            });
        }
        if grants_jump_start {
            add(&Modification::GrantJumpStart)?;
        }
        for effect in ability.data_effects() {
            let escapes = core::cell::RefCell::new(Vec::new());
            effect.any(&|e| {
                if let Effect::Modify { modifications, .. } = e
                    && let [modification] = modifications
                    && KeyedGrant::of_escape(modification).is_some()
                {
                    escapes.borrow_mut().push(modification);
                }
                false
            });
            for modification in escapes.into_inner() {
                add(modification)?;
            }
            let flashbacks = core::cell::RefCell::new(Vec::new());
            effect.any(&|e| {
                if let Effect::GainGraveyardCast {
                    keyword: GraveyardKeyword::Flashback(cost @ FlashbackCost::Mana(_)),
                    ..
                } = e
                {
                    flashbacks.borrow_mut().push(*cost);
                }
                false
            });
            for cost in flashbacks.into_inner() {
                add(&Modification::GrantFlashback { cost })?;
            }
        }
        Ok(())
    }

    /// Registers [`vellum_card::KeyedGrant::FORETELL`] in the game's keyed grants when `ability` is
    /// the foretell that an effect gives cards ([`vellum_card::Ability::foretell_for_less`]), or has
    /// cards become foretold for that cost ([`vellum_card::CastTerms::FORETOLD_FOR_LESS`]).
    pub(crate) fn add_foretell_grant(
        &mut self,
        ability: &vellum_card::Ability,
    ) -> Result<(), Unchecked> {
        let permits = |instruction: &Effect| {
            matches!(instruction, Effect::PermitCast { terms, .. }
                if terms.status == vellum_card::PermitStatus::ForetoldForLess)
        };
        if (ability.is_foretell_for_less()
            || (ability.data_effects()).any(|effect| effect.any(&permits)))
            && !self.keyed_grants.add(vellum_card::KeyedGrant::FORETELL)
        {
            return Err(Unchecked::KeyedGrants);
        }
        Ok(())
    }

    /// Registers [`vellum_card::KeyedGrant::SUSPEND`] in the game's keyed grants when an effect of
    /// `ability` lets a player cast a spell for its suspend cost
    /// ([`vellum_card::CastSubstitute::SuspendCost`]).
    pub(crate) fn add_suspend_cost_grant(
        &mut self,
        ability: &vellum_card::Ability,
    ) -> Result<(), Unchecked> {
        let casts = ability.data_effects().any(|effect| {
            effect.any(&|e| {
                matches!(
                    e,
                    vellum_card::Effect::MayCast {
                        instead: Some(vellum_card::CastSubstitute::SuspendCost),
                        ..
                    }
                )
            })
        });
        if casts && !self.keyed_grants.add(vellum_card::KeyedGrant::SUSPEND) {
            return Err(Unchecked::KeyedGrants);
        }
        Ok(())
    }

    /// Registers what the permissions of `ability` to cast from a graveyard ask for beside a spell's
    /// other costs ([`vellum_card::Ability::cast_from_graveyard_each_turn_paying`]).
    pub(crate) fn add_each_turn_cast(
        &mut self,
        ability: &vellum_card::Ability,
    ) -> Result<(), Unchecked> {
        // Which permission a spell is cast under is settled as the cast begins, before X is chosen.
        if ability.marks_graveyard_cast()
            && !(ability.graveyard_cast()).is_some_and(|spells| of_a_spell_whatever_x(*spells))
        {
            return Err(Unchecked::Filter);
        }
        if let Some(parts) = ability.cast_this_from_graveyard()
            && !self.keyed_grants.add_beside(AddedGrant::own_ability(parts))
        {
            return Err(Unchecked::KeyedGrants);
        }
        let Some(terms) = ability.graveyard_cast_terms() else {
            return Ok(());
        };
        if !of_a_spell_whatever_x(terms.spells) {
            return Err(Unchecked::Filter);
        }
        if terms.parts.is_empty() {
            return Ok(());
        }
        if !self.keyed_grants.add_beside(terms.grant()) {
            return Err(Unchecked::KeyedGrants);
        }
        Ok(())
    }

    /// The number of `rule`, a new one if no card before named it, or why the engine
    /// cannot check it. A rule change is the one written at its address. The compiler may
    /// give two cards that say the same words one address, so one number may be made by
    /// several cards, on different conditions ([`RuleChanges::keep_condition`]).
    pub(crate) fn number(&mut self, rule: &'static RuleChange) -> Result<RuleId, Unchecked> {
        if let Some(id) = self.id(rule) {
            return Ok(id);
        }
        let kind = RuleKind::of(rule)?;
        let counts_spells = matches!(
            rule.what,
            Governed::SpellCosts { nth: Some(_), .. }
                | Governed::AlternativeCost { nth: Some(_), .. }
        ) || rule.what.first_cast_of().is_some();
        if self.list.len() == Rules::CAPACITY
            || (counts_spells
                && self.counting_spells.iter().count() == crate::trackers::MATCHING_PLACES)
        {
            return Err(Unchecked::Rules);
        }
        if let Some(grant) = rule.what.keyed_grant()
            && !self.keyed_grants.add(grant)
        {
            return Err(Unchecked::KeyedGrants);
        }
        if let Some(grant) = rule.what.added_grant()
            && !self.keyed_grants.add_beside(grant)
        {
            return Err(Unchecked::KeyedGrants);
        }
        if let Some(keyword) = rule.what.added_keyword()
            && !self.keyed_grants.add_keyword(keyword)
        {
            return Err(Unchecked::KeyedGrants);
        }
        let id = RuleId(u8::try_from(self.list.len()).expect("fewer than 64 rule changes"));
        self.list.push(rule);
        self.conditions.push(None);
        self.of_kind[kind.index()] = self.of_kind[kind.index()].with(id);
        if matches!(
            rule.what,
            Governed::SpellCosts {
                spells: Filter::Any,
                change: vellum_card::SpellCost::MoreBy(&vellum_card::Amount::Tally(
                    Players::You,
                    vellum_card::Tally::SpellsCast,
                    vellum_card::Span::ThisTurn,
                )),
                nth: None,
            }
        ) {
            let taxes = &mut self.of_kind[RuleKind::SpellCountTax.index()];
            *taxes = taxes.with(id);
        }
        if counts_spells {
            self.counting_spells = self.counting_spells.with(id);
        }
        if kind == RuleKind::SpellCap {
            let cant_cast = &mut self.of_kind[RuleKind::CantCast.index()];
            *cant_cast = cant_cast.with(id);
        }
        // "Can't attack or block" is a ban on blocking too, read where "can't block" is.
        if matches!(rule.what, Governed::AttackOrBlock(_)) {
            let cant_block = &mut self.of_kind[RuleKind::CantBlock.index()];
            *cant_block = cant_block.with(id);
        }
        if kind == RuleKind::SpellsCantBeCountered {
            let counter = &mut self.of_kind[RuleKind::CantBeCountered.index()];
            *counter = counter.with(id);
        }
        // One about "their own turns" also asks whose turn it is, so its spells alone don't settle it.
        if matches!(rule.what, Governed::CastSpells(Filter::Any))
            && rule.when != When::OnlyOnOwnTurn
        {
            self.of_every_spell = self.of_every_spell.with(id);
        }
        if kind.of_players() {
            self.of_players = self.of_players.with(id);
        }
        if rule.what.group().is_some() {
            self.of_groups = self.of_groups.with(id);
        }
        if kind.restricts_attacks() {
            self.restricting_attacks = self.restricting_attacks.with(id);
        }
        self.changes_x_options |= kind == RuleKind::SpellCost || rule.limits_cast_mana_value();
        if let Governed::Player(changes) = rule.what {
            self.for_players = self.for_players.union(changes);
        }
        self.changes_land_plays |= plays_lands(rule, kind);
        if kind.prohibits_activation() {
            self.prohibiting_activation = self.prohibiting_activation.with(id);
        }
        let types = if let Governed::ActivateAbilities {
            sources: AbilitySources::Matching(Filter::Types(types)),
            ..
        } = rule.what
            && matches!(rule.players, Players::EachPlayer)
        {
            self.locking_types = self.locking_types.with(id);
            types
        } else {
            vellum_card::Types::NONE
        };
        self.locked_types.push(types);
        Ok(id)
    }

    /// Keeps `condition` as the one the static ability that makes `rule` for its own
    /// permanent has, so that a check reads it by the rule change's number and walks no
    /// ability. When two abilities name one rule change with different conditions, the
    /// number is marked, and a check reads the condition of each permanent's own ability.
    pub(crate) fn keep_condition(
        &mut self,
        id: RuleId,
        condition: Option<&'static Condition>,
        first: bool,
    ) {
        let kept = &mut self.conditions[id.index()];
        let same = match (*kept, condition) {
            (None, None) => true,
            (Some(kept), Some(condition)) => std::ptr::eq(kept, condition),
            _ => false,
        };
        if !first && !same {
            self.differing_conditions = self.differing_conditions.with(id);
        }
        *kept = condition;
    }

    /// Whether the abilities that make the rule change `id` have different conditions.
    #[inline]
    pub(crate) fn conditions_differ(&self, id: RuleId) -> bool {
        !self
            .differing_conditions
            .common(Rules::NONE.with(id))
            .is_empty()
    }

    /// The condition of the static ability that makes the rule change `id` for its own
    /// permanent, if it has one.
    #[inline]
    pub(crate) fn condition(&self, id: RuleId) -> Option<&'static Condition> {
        self.conditions[id.index()]
    }

    /// The number of `rule`, if a card of the game names it.
    #[inline]
    pub(crate) fn id(&self, rule: &'static RuleChange) -> Option<RuleId> {
        let at = self.list.iter().position(|&r| std::ptr::eq(r, rule))?;
        Some(RuleId(
            u8::try_from(at).expect("fewer than 64 rule changes"),
        ))
    }

    /// For each of `defs`, the rule changes the static abilities of its first two faces
    /// make, and those of any of its faces.
    pub(crate) fn of_cards(&self, defs: &[&'static CardDef]) -> (Vec<[Rules; 2]>, Vec<Rules>) {
        let of = |def: &CardDef, i: usize| {
            (def.faces.get(i)).map_or(Rules::NONE, |face| self.of_face(face))
        };
        let faces = defs.iter().map(|def| [of(def, 0), of(def, 1)]).collect();
        let any = defs
            .iter()
            .map(|def| (def.faces.iter()).fold(Rules::NONE, |r, face| r.union(self.of_face(face))))
            .collect();
        (faces, any)
    }

    /// The rule changes the static abilities of `face` that work on the battlefield make, by
    /// their numbers. One that works only on the stack, as affinity does, is read of the spell.
    pub(crate) fn of_face(&self, face: &Face) -> Rules {
        (face.abilities.iter())
            .filter(|ability| {
                ability.kind() == AbilityKind::Static
                    && ability.zones().contains(vellum_card::Zone::Battlefield)
            })
            .filter_map(|ability| self.id(ability.rule()?))
            .fold(Rules::NONE, Rules::with)
    }

    #[inline]
    pub(crate) fn get(&self, id: RuleId) -> &'static RuleChange {
        self.list[id.index()]
    }

    #[inline]
    pub(crate) fn of_kind(&self, kind: RuleKind) -> Rules {
        self.of_kind[kind.index()]
    }

    #[inline]
    pub(crate) fn changes_land_plays(&self) -> bool {
        self.changes_land_plays
    }

    #[inline]
    pub(crate) fn of_every_spell(&self) -> Rules {
        self.of_every_spell
    }

    /// The rule changes that apply to players ([`RuleKind::of_players`]).
    #[inline]
    pub(crate) fn of_players(&self) -> Rules {
        self.of_players
    }

    #[inline]
    pub(crate) fn counting_spells(&self) -> Rules {
        self.counting_spells
    }

    #[inline]
    pub(crate) fn sheltering(&self) -> Rules {
        self.sheltering
    }

    /// Notes that a resolved effect starts `id` on the player it protects.
    pub(crate) fn keep_shelter(&mut self, id: RuleId) {
        self.sheltering = self.sheltering.with(id);
    }

    #[inline]
    pub(crate) fn restricting_attacks(&self) -> Rules {
        self.restricting_attacks
    }

    #[inline]
    pub(crate) fn prohibiting_activation(&self) -> Rules {
        self.prohibiting_activation
    }

    #[inline]
    pub(crate) fn of_groups(&self) -> Rules {
        self.of_groups
    }

    #[inline]
    pub(crate) fn locking_types(&self) -> Rules {
        self.locking_types
    }

    #[inline]
    pub(crate) fn locked_types(&self, id: RuleId) -> vellum_card::Types {
        self.locked_types[id.index()]
    }
}

mod combat;
mod filters;
use combat::{of_combat, of_more_blocks};
use filters::{
    of_a_permanent, of_a_permanent_or_the_chosen_color, of_a_permanent_or_the_chosen_type,
    paid_beside,
};

#[cfg(test)]
#[path = "rule_changes/tests/fixtures.rs"]
pub(crate) mod fixtures;

#[cfg(test)]
mod tests;
