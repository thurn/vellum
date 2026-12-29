//! The capabilities a game's card definitions give it, found from every part of each face:
//! its keywords, casting options and costs, and each ability's body, rule, replacement and
//! continuous effect.
//!
//! Implements: none. Finds the mechanics a game's card pool can use.

use vellum_card::definition::Shape;
use vellum_card::{
    Ability, AbilityKind, Behavior, CardDef, CostAction, CostPart, Designation, FACE_DOWN, Face,
    Modification, Replacement, Subtype, Words, Zone,
};

mod copies;
mod emblems;
mod replacements;
use copies::copy_capabilities;
use emblems::{
    gives_activated_emblem, gives_emblem_looking_back, gives_linked_emblem, gives_static_emblem,
};
use replacements::replacement_capabilities;

use super::body::{body_capabilities, restriction_capabilities};
use super::facts::{
    facts_read_by, facts_read_by_amount, facts_read_by_condition, facts_read_by_cost_filters,
    is_counter_payment,
};
use super::game::{gives_limiting_emblem, sacrifice_alternatives};
use super::keywords::{counter_capabilities, keyword_capabilities, keyword_grants};
use super::{Capabilities, Capability, granted_trigger};
use crate::rule_changes::RuleKind;
use crate::static_ability::Inputs;
use crate::subtypes::SubtypeNumbers;

impl Capability {
    /// The capabilities of every face and subtype the game can contain.
    #[inline]
    pub(in crate::table) fn of_game(defs: &[&CardDef], subtypes: &SubtypeNumbers) -> Capabilities {
        let mut capabilities = defs
            .iter()
            .flat_map(|d| d.faces)
            .fold(Self::of(&FACE_DOWN), |c, f| c | Self::of(f));
        capabilities |= sacrifice_alternatives(defs, capabilities);
        if subtypes.has(Subtype::Saga).possible() {
            capabilities |= Self::Saga.bit();
        }
        // A later Role of the same player on a permanent puts an earlier one into the graveyard.
        if subtypes.has(Subtype::Equipment).possible()
            || subtypes.has(Subtype::Fortification).possible()
            || subtypes.has(Subtype::Role).possible()
            || capabilities.contains(Self::PlayerAttachments)
        {
            capabilities |= Self::AttachmentStateChecks.bit();
        }
        if defs.iter().any(|def| def.shape.is_split()) {
            capabilities |= Self::Split.bit() | Self::OtherZoneCharacteristics.bit();
        }
        if defs.iter().any(|def| def.shape == Shape::Room) {
            capabilities |= Self::Rooms.bit();
        }
        if capabilities.intersects(Self::Split.bit() | Self::Merges.bit()) {
            capabilities |= Self::OtherFaceAbilities.bit();
        }
        if defs.iter().any(|def| def.shape == Shape::Prepared) {
            capabilities |= Self::Preparation.bit();
        }
        if defs
            .iter()
            .any(|def| matches!(def.shape, Shape::Designation(_)))
        {
            capabilities |= Self::PlayerMarks.bit();
        }
        // A dungeon comes into the game only as a player ventures (see CR 309.2), and a
        // player's place in it is marked on them.
        if defs
            .iter()
            .any(|def| crate::table::dungeons::is_dungeon(def))
        {
            capabilities |= Self::Dungeons.bit() | Self::PlayerMarks.bit();
            if capabilities.contains(Self::AlternativeCostRule) {
                // Rollouts cap repeated free casting in games that can venture.
                capabilities |= Self::SpellsCast.bit() | Self::LifeLost.bit();
            }
        }
        if defs.iter().any(|def| has_two_land_faces(def)) {
            capabilities |= Self::TwoLandFaces.bit();
        }
        if defs.iter().any(|def| gives_linked_emblem(def)) {
            capabilities |= Self::LinksEmblems.bit();
        }
        if defs.iter().any(|def| gives_static_emblem(def)) {
            capabilities |= Self::EmblemStatics.bit();
        }
        if defs.iter().any(|def| gives_emblem_looking_back(def)) {
            capabilities |= Self::EmblemsLookBack.bit();
        }
        if defs.iter().any(|def| gives_limiting_emblem(def)) {
            capabilities |= Self::EmblemLimitsDamage.bit();
        }
        if defs.iter().any(|def| gives_activated_emblem(def)) {
            capabilities |= Self::ActivatesFromGraveyardOrExile.bit();
        }
        if capabilities.intersects(
            Self::SpellsCast.bit()
                | Self::SpellsCastThisGame.bit()
                | Self::NamedCastsThisGame.bit()
                | Self::TracksSpellNamesCastThisTurn.bit()
                | Self::NoncreatureSpellsCast.bit()
                | Self::SpellColorsCast.bit()
                | Self::NoncreatureSpellTypesCast.bit()
                | Self::SpellsWarped.bit()
                | Self::HeldAsCast.bit(),
        ) {
            capabilities |= Self::TracksSpellCasts.bit();
        }
        capabilities | copy_capabilities(defs, capabilities)
    }

    /// The capabilities a face gives a game that can contain it.
    #[allow(clippy::too_many_lines)]
    pub(in crate::table) fn of(face: &Face) -> Capabilities {
        let mut found = casting_capabilities(face) | keyword_capabilities(face.keywords);
        // These reveals share miracle's pause during a draw and its count of actual draws.
        if face.abilities.iter().chain(face.grants).any(|a| {
            a.trigger().is_some_and(|tr| {
                matches!(
                    tr.event,
                    vellum_card::TriggerEvent::RevealFirstDraw
                        | vellum_card::TriggerEvent::RevealFirstDrawOnYourTurn
                        | vellum_card::TriggerEvent::RevealFirstDrawEachTurn
                )
            })
        }) {
            found |= Capability::RevealFirstDraw.bit()
                | Capability::Miracle.bit()
                | Capability::CardsDrawn.bit();
        }
        for change in face.excepts.iter().flat_map(|exception| exception.0) {
            if let vellum_card::CopyChange::AddKeywords(keywords) = *change {
                found |= keyword_capabilities(keywords);
            }
            if let vellum_card::CopyChange::IfCreature { counter, .. } = *change {
                found |= counter_capabilities(counter);
            }
            // A copy that is no permanent has the card types an exception adds as well.
            found |= Capabilities::when(
                matches!(change, vellum_card::CopyChange::AddCardTypes(_)),
                Capability::OtherZoneCharacteristics,
            );
        }
        if Inputs::of(face) != Inputs::NONE
            || (face.grants.iter()).any(|a| Inputs::of_granted(a) != Inputs::NONE)
        {
            found |= Capability::LayerInputs.bit();
        }
        found |= Capabilities::when(
            unwatched_state_trigger(face),
            Capability::UnwatchedStateTrigger,
        );
        if !face.grants.is_empty() {
            found |= Capability::Grants.bit();
        }
        let grants_choice =
            (face.grants.iter()).any(|a| a.replacement().is_some_and(Replacement::asks_as_enters));
        found |= Capabilities::when(grants_choice, Capability::GrantsEntryChoice);
        let grants_damage = (face.grants.iter()).any(crate::listener::replaces_own_damage);
        found |= Capabilities::when(grants_damage, Capability::GrantsDamageReplacement);
        found |= Capabilities::when(grants_damage, Capability::GatherDamage);
        found |= replacements::granted_of_death(face.grants);
        found |= replacements::granted_sunburst(face.grants);
        let grants_rule = face.grants.iter().any(|a| a.rule().is_some());
        found |= Capabilities::when(grants_rule, Capability::GrantsRule);
        let grants_player_rule = (face.grants.iter()).any(crate::listener::changes_player_rules);
        found |= Capabilities::when(grants_player_rule, Capability::GrantsPlayerRule);
        let leaving_again = (face.abilities.iter().chain(face.grants))
            .any(|a| a.rule().is_some_and(|rule| rule.what.asks_of_leaving()));
        found |= Capabilities::when(leaving_again, Capability::LeavingCausesAgain);
        let gives_triggers = (0..face.grants.len()).any(|i| {
            face.grants[i].trigger().is_some() && crate::listener::given_by_exception(face, i)
        });
        if gives_triggers {
            found |= Capability::GivesTriggers.bit();
        }
        if (0..face.grants.len()).any(|i| granted_trigger(face, i)) {
            found |= Capability::GrantsTriggers.bit();
        }
        // A battle can be attacked, loses defense counters to damage and has state-based
        // actions of its own (see CR 310.5, 310.6 and 704.5v to 704.5y).
        if face.types.contains(vellum_card::Types::BATTLE) {
            found |= Capability::Battles.bit();
        }
        let world = face.supertypes.contains(vellum_card::Supertypes::WORLD);
        found |= Capabilities::when(world, Capability::WorldRule);
        if face
            .abilities
            .iter()
            .filter(|a| a.spend().is_some())
            .count()
            > 1
        {
            found |= Capability::SeveralRestrictedAbilities.bit();
        }
        // "Return it to the battlefield. It's an Aura enchantment": it chooses as any Aura does.
        let makes_aura = || {
            (face.abilities.iter().chain(face.grants)).any(vellum_card::Ability::makes_aura_enter)
        };
        if face.subtypes.read(&Words::NONE).contains(Subtype::Aura) || makes_aura() {
            found |= Capability::ChoosesAsEnters.bit();
            if face.abilities.iter().chain(face.grants).any(|ability| {
                ability.kind() == AbilityKind::Spell
                    && ability.targets().iter().any(|target| {
                        matches!(
                            target.kind,
                            vellum_card::TargetKind::Player
                                | vellum_card::TargetKind::PermanentOrPlayer
                                | vellum_card::TargetKind::PermanentOrOpponent
                                | vellum_card::TargetKind::DamagedPermanentOrPlayer
                        )
                    })
            }) {
                found |= Capability::PlayerAttachments.bit();
            }
        }
        if face.abilities.iter().any(crate::table::is_consumed)
            && (face.types.intersects(vellum_card::Types::LAND)
                || face.abilities.iter().any(crate::table::is_simple))
        {
            found |= Capability::SacrificeAlternative.bit();
        }
        if face.abilities.iter().chain(face.grants).any(|a| {
            a.layer()
                .is_some_and(|spec| spec.modifications.contains(&Modification::Control))
        }) {
            found |= Capability::StaticControl.bit();
        }
        // An ability a permanent is granted reads what one of its own does.
        if face.grants.iter().any(|a| a.layer().is_some()) {
            found |= Capability::GrantsLayerEffect.bit();
        }
        if face.grants.iter().any(|a| {
            crate::table::is_simple(a)
                || crate::table::is_consumed(a)
                || crate::table::is_granted_with_mana_price(a)
                || crate::table::is_granted_with_life_price(a)
                || crate::table::is_restricted_grant(a)
        }) {
            found |= Capability::GrantsMana.bit();
        }
        // The permanent may make mana for {T} alone with an ability of its own, as Llanowar Elves
        // does when it returns as a Treasure.
        if face.grants.iter().any(crate::table::is_consumed) {
            found |= Capability::SacrificeAlternative.bit();
        }
        // The permanent may have a restricted mana ability of its own, or two such grants.
        if face.grants.iter().any(crate::table::is_restricted_grant) {
            found |= Capability::GrantsRestrictedMana.bit()
                | Capability::SeveralRestrictedAbilities.bit()
                // Beside a Treasure's own ability, which sacrifices it.
                | Capability::SacrificeAlternative.bit();
        }
        if (0..face.grants.len()).any(|i| crate::elsewhere::given_to_spells(face, i)) {
            found |= Capability::GivesItsSpellTriggers.bit();
        }
        let activated_in_exile = (0..face.grants.len()).any(|i| {
            face.grants[i].kind() == AbilityKind::Activated
                && crate::listener::given_in_exile(face, i)
        });
        found |= Capabilities::when(activated_in_exile, Capability::GivesCardAbilities);
        for a in face.abilities.iter().chain(face.grants) {
            found |= super::targets::amounts(a);
            // The permanent remembers the colors spent on its spell, and so does one that enters
            // as a copy, whose own card does not count them.
            if a.counts_colors_as_it_enters() {
                found |= Capability::ManaSpent.bit()
                    | Capability::ManaSpentOnAnySpell.bit()
                    | Capability::EntersReadingManaSpent.bit();
            }
            if a.kind() == AbilityKind::Activated && a.cost().moves_chosen() {
                found |= Capability::ActivationSacrifice.bit();
            }
            // Toxic's combat damage gives poison counters (see CR 702.164c), which a player
            // keeps in the player counter rows.
            if a.toxic_value().is_some() {
                found |= Capability::DamageKeywords.bit() | Capability::PlayerCounters.bit();
            }
            // A spell with split second limits what players may do while it is on the stack
            // (see CR 702.61a), which priority reads only in a game with such a spell.
            if a.is_split_second() {
                found |= Capability::StackStatics.bit();
            }
            // Exert is chosen as its creature is declared as an attacker (see CR 701.43d), and
            // an exerted creature skips its exerter's next untap (see CR 701.43a).
            if a.is_exert() {
                found |= Capability::AttackChoices.bit() | Capability::SkipsUntap.bit();
            }
            // "Exert Basri" as a cost: the permanent skips its exerter's next untap too, with
            // no choice as it attacks.
            if a.cost().does(CostAction::Exert) {
                found |= Capability::SkipsUntap.bit();
            }
            // Only the player who secretly chose a value can reveal it as a cost.
            if a.cost().does(CostAction::RevealChoice) {
                found |= Capability::SecretChoices.bit();
            }
            // Enlist is chosen as its creature is declared as an attacker (see CR 702.154a).
            if a.is_enlist() {
                found |= Capability::AttackChoices.bit();
            }
            // Day and night change as each turn begins by the spells its previous active
            // player cast (see CR 502.2), and the designation is kept among the player marks.
            // A player's speed is kept among the player marks, and a permanent with start
            // your engines! gives its controller one (see CR 702.179a). A max speed ability is
            // there only at speed 4 (see CR 702.178a).
            if a.is_start_your_engines() || a.designation() == Designation::MaxSpeed {
                found |= Capability::Speed.bit() | Capability::PlayerMarks.bit();
            }
            if a.is_daybound() || a.is_nightbound() {
                found |= Capability::DayNight.bit()
                    | Capability::SpellsCast.bit()
                    | Capability::PlayerMarks.bit();
            }
            // A card with splice may be revealed from its caster's hand as a spell is cast
            // (see CR 702.47a), which casting asks only in a game with such a card.
            if a.splice().is_some() {
                found |= Capability::Splice.bit();
            }
            // Rebound asks, as its spell resolves, whether the spell was cast from a hand (see
            // CR 702.88a), which a spell remembers only in a game with such a card.
            if a.is_rebound() {
                found |= Capability::RemembersCast.bit();
            }
            if a.chapter_numbers().is_some() {
                found |= Capability::Saga.bit();
            }
            if let Some(replacement) = a.replacement() {
                found |= replacement_capabilities(replacement, a.condition());
            }
            if crate::elsewhere::in_graveyard(a).is_some() {
                found |= Capability::GraveyardStatics.bit() | Capability::LayerInputs.bit();
            }
            if crate::elsewhere::enters_with_counters(a).is_some() {
                found |= Capability::GraveyardEntersCounters.bit();
            }
            if crate::elsewhere::on_the_stack(a).is_some() {
                found |= Capability::GivesItsSpellTriggers.bit();
            }
            if let Some(spec) = a.layer() {
                if matches!(spec.affected, vellum_card::Objects::Everywhere(_)) {
                    found |= Capability::ReachesElsewhere.bit();
                }
                let self_static = spec.is_off_battlefield_self_static();
                if self_static || a.defines_own_subtypes() {
                    found |=
                        Self::OffBattlefieldSelfStatic.bit() | Self::OtherZoneCharacteristics.bit();
                }
                if spec.modifications.iter().any(|m| {
                    matches!(m, Modification::DefinePt { .. })
                        || (self_static && matches!(m, Modification::SetBasePt(..)))
                }) {
                    found |= Capability::DefinesPt.bit();
                }
                for modification in spec.modifications {
                    if modification.sets_name().is_some() {
                        found |= Capability::SetsNames.bit();
                    }
                    found |= super::set::kept_by_layers(modification);
                }
                found |= keyword_grants(spec.modifications);
            }
            if let Some(restriction) = a.spend() {
                found |= restriction_capabilities(restriction);
            }
            if a.is_companion() {
                found |= Capability::Companion.bit();
            }
            if a.trigger().is_some_and(|t| t.cancel_cost.is_some()) {
                found |= Capability::CancelableDelayed.bit();
            }
            if a.opening_hand_action().is_some() {
                found |= Capability::OpeningHand.bit();
            }
            if a.mulligan_action().is_some() {
                found |= Capability::ActsInsteadOfMulligan.bit();
            }
            if a.forbids_spending_mana() {
                found |= Capability::CantSpendMana.bit();
            }
            if a.spends_only_mana_from().is_some() || a.spends_only_mana_from_basic_lands() {
                found |= Capability::MarksMana.bit();
            }
            if a.self_cast_zone() == Some(vellum_card::Zone::Graveyard)
                || a.self_cast_using()
                    .is_some_and(|(zone, _)| zone == vellum_card::Zone::Graveyard)
            {
                found |= Capability::GraveyardCasts.bit();
            }
            // Echo asks, at its controller's upkeep, whether its permanent came under their
            // control since their last upkeep (see CR 702.30a), which the rules mark only in a
            // game with such a card.
            if a.is_echo() {
                found |= Capability::Echo.bit();
            }
            found |= Capabilities::when(a.is_epic(), Capability::Epic);
            if let Some(terms) = a.graveyard_cast_paying() {
                found |=
                    Capability::CastsFromGraveyard.bit() | super::given_costs::beside(terms.parts);
            }
            found |= Capabilities::when(a.marks_graveyard_cast(), Capability::MarksGraveyardCasts);
            if a.plays_from_outside() {
                found |= Capability::OffersSideboard.bit() | Capability::OffersEachTurn.bit();
            }
            if a.graveyard_cast().is_some() || a.grants_each_type_from_graveyard() {
                found |= Capability::CastsFromGraveyard.bit();
            }
            found |= a
                .bands_with()
                .map_or(Capabilities::NONE, |_| Capability::Banding.bit());
            if a.rule().is_some_and(|rule| rule.what.takes_part_of_turn()) {
                found |= Capability::TurnStructure.bit();
            }
            if a.is_static_on_the_stack()
                && a.rule().is_some_and(|rule| {
                    matches!(rule.what, vellum_card::Governed::SpellCosts { .. })
                })
            {
                found |= Capability::SelfCostReduction.bit();
            }
            let eminence = crate::elsewhere::cheapens_from_command_zone(a);
            found |= Capabilities::when(eminence, Capability::Eminence);
            if a.rule()
                .is_some_and(|rule| RuleKind::of(rule).is_ok_and(RuleKind::is_combat))
            {
                found |= Capability::CombatRequirements.bit();
            }
            if matches!(
                a.designation(),
                Designation::LevelUp(_)
                    | Designation::AtLevel(_)
                    | Designation::ToSolve
                    | Designation::Solved
                    | Designation::Infinity
                    | Designation::MaxSpeed
                    | Designation::Anchor(_)
            ) {
                found |= Capability::DesignatedAbilities.bit();
            }
            // "Waterbend {X}": which X can be paid depends on what can be tapped for it.
            if a.cost().measure() == Some(vellum_card::Measure::ForGenericX) {
                found |= Capability::PaysWithObjects.bit();
            }
            found |= body_capabilities(a.body());
            found |= super::turn_facts::departed_costs(a);
            if let Some(modal) = a.modes() {
                found |= Capability::ModalSpells.bit();
                if modal.has_mode_costs() || a.escalation_part().is_some() {
                    found |= Capability::CostedModes.bit();
                }
                if a.escalation_part()
                    .is_some_and(CostPart::requires_permanent)
                {
                    found |= Capability::UsesPermanentToCast.bit();
                }
                if let Some(shared) = modal.shared {
                    found |= body_capabilities(Behavior::Data(shared));
                }
                for mode in modal.modes {
                    found |= body_capabilities(Behavior::Data(mode.effect));
                }
            }
            if a.cost().is_loyalty() {
                found |= Capability::LoyaltyActivated.bit();
            }
            found |= mana_capabilities(a);
            if let Some(change) = a.changes_mana() {
                found |= super::mana_change_capabilities(change);
            }
            found |= super::game::activation_zones(a);
            // Scavenge reads the card its cost exiled as it last was in the graveyard, and
            // transmute the card its cost discarded as it last was in the hand.
            found |= Capabilities::when(a.reads_its_moved_card(), Capability::ReadsPaid);
            found |= facts_read_by(a);
        }
        found
    }
}

/// Whether `def` is a modal double-faced card whose faces are both lands
/// ([`Capability::TwoLandFaces`]).
fn has_two_land_faces(def: &CardDef) -> bool {
    def.shape == Shape::Modal
        && (def.face_ixs()).all(|ix| def.face(ix).types.intersects(vellum_card::Types::LAND))
}

/// The capabilities a mana ability gives a game: none for any other ability.
fn mana_capabilities(a: &Ability) -> Capabilities {
    if a.kind() != AbilityKind::Mana {
        return Capabilities::NONE;
    }
    let mut found = Capabilities::NONE;
    if a.asks() {
        found |= Capability::ManaAbilityChoices.bit();
    }
    if crate::table::is_instant_mana(a) || crate::table::is_sorcery_mana(a) {
        found |= Capability::InstantMana.bit();
    }
    if crate::table::is_hand_mana(a) {
        found |= Capability::HandMana.bit();
    }
    // A cost that takes cards from a graveyard must leave the card that made its mana gone, so it is
    // checked together with its mana, as it is beside an outlet that takes such cards.
    if crate::table::is_graveyard_mana(a) {
        found |= Capability::GraveyardMana.bit() | Capability::CardOutlet.bit();
    }
    if crate::table::is_priced(a) {
        found |= Capability::PricedMana.bit();
        if let Some(cost) = crate::table::outlet_part(a) {
            found |= Capability::ManaOutlet.bit();
            found |= Capabilities::when(cost.takes_cards(), Capability::CardOutlet);
        }
    }
    // X is announced as the activation begins.
    if crate::table::announces_x(a) {
        found |= Capability::ManaReplacementOrder.bit();
    }
    // Which cards to reveal is asked as the activation runs, as an order of replacements is. The
    // cards are in the hand as the mana is made, so a cost pays its mana before it discards.
    if crate::table::reveal_mana(a).is_some() {
        found |= Capability::ManaReplacementOrder.bit() | Capability::HandMana.bit();
    }
    // So is a color that each plan of the term chose for itself, and the player who gets the mana.
    if a.is_for_chosen_player()
        || a.reads_color_of_mana()
        || a.product().iter().any(|term| term.asks_color_as_paid())
    {
        found |= Capability::ManaReplacementOrder.bit();
    }
    // Priority alone offers one that taps X permanents, and they are picked as it runs.
    if crate::table::tap_x_mana(a).is_some() {
        found |= Capability::InstantMana.bit() | Capability::ManaReplacementOrder.bit();
    }
    // How many counters to remove is asked as the activation runs too.
    if crate::table::counted_removal(a).is_some() {
        found |= Capability::ManaReplacementOrder.bit();
    }
    if crate::table::mana_life(a) != 0
        || crate::table::mana_energy(a) != 0
        || crate::table::is_unlimited(a)
    {
        found |= Capability::LifeOrUnlimitedMana.bit();
    }
    if crate::table::mana_abilities::is_consumed_without_tap(a) {
        found |= Capability::SacrificeAlternative.bit();
    }
    // The sequence solver reads the terms of a product, including a choice shared
    // by several mana, and checks conditions and activation limits.
    if a.produces() == vellum_card::ManaSet::NONE
        || crate::table::mana_abilities::chooses_one_kind(a)
        || a.condition().is_some()
        || a.limit() != vellum_card::Limit::None
    {
        found |= Capability::ManaChanges.bit();
    }
    found
}

/// Whether `face` has a state trigger that [`Capability::UnwatchedStateTrigger`] describes. The
/// recompute finds what a granted ability's continuous effect reads
/// ([`Inputs::of_granted`]) and not what a granted state trigger's condition does, so a
/// granted state trigger is never watched.
fn unwatched_state_trigger(face: &Face) -> bool {
    let unwatched = |a: &Ability| {
        crate::static_ability::state_condition(a).is_some_and(|condition| {
            !crate::static_ability::watched(condition)
                || a.condition().is_some()
                || a.designation() != Designation::None
        })
    };
    face.abilities.iter().any(unwatched)
        || (face.grants.iter()).any(|a| crate::static_ability::state_condition(a).is_some())
}

/// A choice of costs in a face's additional cost, casting options or abilities' costs has
/// casting ask which alternative is paid, and counters a cost puts, in any of them, switch on
/// what those counters need.
fn cost_choice_capabilities(face: &Face) -> Capabilities {
    let parts = face
        .additional_cost
        .iter()
        .chain(face.casting.iter().flat_map(|option| option.parts()))
        .chain((face.abilities.iter().chain(face.grants)).flat_map(|a| a.cost().parts().iter()));
    let mut found = Capabilities::NONE;
    for part in parts {
        let alternatives = part.alternatives();
        if !alternatives.is_empty() {
            found |= Capability::CostChoices.bit();
        }
        for part in
            core::iter::once(part).chain(alternatives.iter().flat_map(vellum_card::Cost::parts))
        {
            if let CostPart::Chosen(
                CostAction::PutCounters(kind, _) | CostAction::PutXCounters(kind),
                _,
            )
            | CostPart::This(CostAction::PutCounters(kind, _)) = part
            {
                found |= counter_capabilities(*kind);
            }
        }
    }
    found
}

/// The capabilities of a way to cast that a keyword of the `CostKeyword` table names:
/// jump-start, mayhem and beam me up cast their card from a graveyard, as flashback does, and
/// sneak is offered in its caster's declare blockers step, outside the usual timing of its spell.
fn keyed_capabilities(keyword: vellum_card::CostKeyword) -> Capabilities {
    if keyword.zone() == Zone::Graveyard {
        Capability::GraveyardCasts.bit()
    } else if keyword.window().is_some() {
        Capability::SneakWindow.bit()
    } else {
        Capabilities::NONE
    }
}

/// What a face's own conditions on when it can be cast read: "Cast this spell only ..." and
/// "If ..., you may cast this spell as though it had flash".
fn timing_capabilities(face: &Face) -> Capabilities {
    use vellum_card::{Keywords, Modification, Objects};

    let read = |condition: Option<&vellum_card::Condition>, capability: Capability| {
        condition.map_or(Capabilities::NONE, |condition| {
            capability.bit() | facts_read_by_condition(condition)
        })
    };
    let legendary = if face.is_legendary_spell() {
        Capability::CastConditions.bit()
    } else {
        Capabilities::NONE
    };
    let mut static_flash = Capabilities::NONE;
    for layer in face.abilities.iter().filter_map(Ability::layer) {
        let adds_flash = layer.affected == Objects::This
            && layer
                .modifications
                .iter()
                .any(|m| matches!(m, Modification::AddKeywords(k) if k.contains(Keywords::FLASH)));
        if adds_flash {
            static_flash |= Capability::FlashConditions.bit()
                | layer
                    .condition
                    .as_ref()
                    .map_or(Capabilities::NONE, facts_read_by_condition);
        }
    }
    legendary
        | read(face.cast_condition, Capability::CastConditions)
        | read(face.flash_if, Capability::FlashConditions)
        | Capabilities::when(
            face.flash_if_targeting().is_some(),
            Capability::LimitsCastTargets,
        )
        | static_flash
}

/// The capabilities that come from a face's casting options, costs and permissions.
#[allow(clippy::too_many_lines)] // One exhaustive match, a line per option.
fn casting_capabilities(face: &Face) -> Capabilities {
    use vellum_card::{CastingOption, CostKeyword};

    let searching = face.permits_cast_while_searching();
    let mut found = Capabilities::when(searching, Capability::CastWhileSearching)
        | Capabilities::when(face.cost.snow() > 0, Capability::MarksMana)
        | Capabilities::when(face.x_mana().is_some(), Capability::SpendOnlyOnX);
    // A splice cost is an additional cost of the spell spliced onto (see CR 702.47a).
    let splice_parts =
        || (face.abilities.iter().filter_map(Ability::splice)).flat_map(|(_, cost)| cost.parts());
    if face
        .additional_cost
        .iter()
        .chain(face.casting.iter().flat_map(|option| option.parts()))
        .chain(splice_parts())
        .any(CostPart::requires_permanent)
    {
        found |= Capability::UsesPermanentToCast.bit();
    }
    if face
        .additional_cost
        .iter()
        .chain(face.casting.iter().flat_map(|option| option.parts()))
        .any(is_counter_payment)
    {
        found |= Capability::PlayerCounters.bit();
    }
    // What a filter of the cost asks, as "sacrifice a creature that dealt damage this turn" does.
    for part in face
        .additional_cost
        .iter()
        .chain(face.casting.iter().flat_map(|option| option.parts()))
        .chain(splice_parts())
    {
        found |= facts_read_by_cost_filters(part);
    }
    // What the spell targets decides the evidence it asks for, and so which targets its caster can
    // pay for.
    found |= Capabilities::when(
        (face.additional_cost.iter()).any(CostPart::is_evidence_of_targets),
        Capability::PricesByTargets,
    );
    found |= Capabilities::when(
        (face.additional_cost.iter())
            .chain(face.casting.iter().flat_map(|option| option.parts()))
            .any(|part| part.evidence().is_some()),
        Capability::CollectsEvidence,
    );
    found |= Capabilities::when(
        (face.additional_cost.iter()).any(CostPart::processes),
        Capability::ProcessesExiled,
    );
    found |= timing_capabilities(face);
    found |= cost_choice_capabilities(face);
    // A spell's waterbend cost taps artifacts and creatures for generic mana, as improvise does
    // (see CR 701.67a).
    // The objects another cost exiles may be linked as those delve exiles are (see CR 607.2q).
    if face.waterbends() || face.links_exiled_cost() || face.links_beheld_card() {
        found |= Capability::PaysWithObjects.bit();
    }
    for option in face.casting {
        if option.mana_from().is_some() || option.cost().snow() > 0 {
            found |= Capability::MarksMana.bit();
        }
        if let Some(condition) = option.stated_condition() {
            found |= facts_read_by_condition(condition);
        }
        // Spectacle's and surge's conditions read the life lost and the spells cast this turn,
        // and mayhem's whether its card was discarded this turn.
        if let Some(condition) = option.cost_keyword().and_then(CostKeyword::condition) {
            found |= facts_read_by_condition(condition);
        }
    }
    // A Phyrexian symbol in the mana cost, an alternative or additional cost or an ability's
    // cost has casting ask how many of them are paid with life.
    if face.cost.phyrexian() > 0
        || face
            .casting
            .iter()
            .any(|option| option.cost().phyrexian() > 0)
        || (face.abilities.iter().chain(face.grants)).any(|a| a.cost().mana.phyrexian() > 0)
    {
        found |= Capability::Phyrexian.bit();
    }
    face.casting.iter().fold(found, |found, option| {
        found
            | match option {
                CastingOption::FromExile => {
                    Capability::CastsExiled.bit() | Capability::CastsSelfFromExile.bit()
                }
                CastingOption::Mutate { .. } => Capability::Merges.bit(),
                CastingOption::Morph(_)
                | CastingOption::Megamorph(_)
                | CastingOption::Disguise(_) => Capability::Morph.bit(),
                CastingOption::DisguiseReduced { less, .. } => {
                    Capability::Morph.bit() | facts_read_by_amount(less)
                }
                CastingOption::Escape { .. }
                | CastingOption::Flashback { .. }
                | CastingOption::FlashbackMinX { .. }
                | CastingOption::Disturb(_)
                | CastingOption::Retrace
                | CastingOption::FromGraveyardAlt { .. }
                | CastingOption::Aftermath => Capability::GraveyardCasts.bit(),
                CastingOption::FromGraveyardAltExiled { .. } => {
                    Capability::GraveyardCasts.bit() | Capability::ConditionalGraveyardCasts.bit()
                }
                CastingOption::FromGraveyard {
                    enters_with,
                    only_if,
                    ..
                } => {
                    Capability::GraveyardCasts.bit()
                        | Capabilities::when(
                            only_if.is_some(),
                            Capability::ConditionalGraveyardCasts,
                        )
                        | enters_with.map_or(Capabilities::NONE, counter_capabilities)
                }
                CastingOption::Keyed { keyword, .. }
                | CastingOption::KeyedParts { keyword, .. } => keyed_capabilities(*keyword),
                // Miracle asks only of the first card a player draws each turn, so the cards
                // each player drew this turn are counted.
                CastingOption::Miracle(_) => {
                    Capability::Miracle.bit() | Capability::CardsDrawn.bit()
                }
                // Multikicker and squad are paid any number of times, counted as replicate's is.
                CastingOption::Replicate { .. }
                | CastingOption::Multikicker(_)
                | CastingOption::Squad(_) => Capability::Replicate.bit(),
                CastingOption::Reduced { keyword, .. } => super::given_costs::reduced(*keyword),
                // A spell whose cast may sacrifice permanents chooses them as it is cast.
                CastingOption::ReducingSacrifice { .. }
                | CastingOption::OptionalSacrificeMany { .. }
                | CastingOption::ReducingExileFromHand { .. }
                | CastingOption::ReducingTap { .. } => Capability::UsesPermanentToCast.bit(),
                // The cards exiled are linked to the spell, for "a card exiled with" its permanent.
                CastingOption::ReducingExileFromGraveyard { .. } => {
                    Capability::UsesPermanentToCast.bit() | Capability::PaysWithObjects.bit()
                }
                // Madness's exile trigger, blitz's end-step sacrifice and casualty's and
                // conspire's copy are abilities the paid option supplies. The opponent promised a gift is
                // remembered as the spell becomes cast, and by the permanent it becomes.
                CastingOption::Madness(_)
                | CastingOption::Blitz { .. }
                | CastingOption::Casualty(_)
                | CastingOption::Conspire
                | CastingOption::Gift => Capability::CastResolutionTriggers.bit(),
                // X of casualty X is read from the creature its cost took.
                CastingOption::CasualtyX { .. } => {
                    Capability::CastResolutionTriggers.bit() | Capability::ReadsPaid.bit()
                }
                // Buyback reads, as the spell resolves, whether its cost was paid.
                CastingOption::Buyback(_) | CastingOption::BuybackParts { .. } => {
                    Capability::RemembersCast.bit()
                }
                // A bestowed Aura becomes unattached and stops being bestowed (see CR 702.103f).
                CastingOption::Bestow { .. } => Capability::AttachmentStateChecks.bit(),
                // Whether its cost can be paid says whether the spell may be cast now.
                CastingOption::AdditionalForFlash { .. }
                | CastingOption::TeamworkFlash(_)
                | CastingOption::AlternativeAsInstant { .. } => Capability::FlashConditions.bit(),
                CastingOption::Foretell(_)
                | CastingOption::Bargain
                | CastingOption::Evidence(_)
                | CastingOption::Teamwork(_)
                | CastingOption::Additional { .. }
                | CastingOption::Entwine { .. }
                | CastingOption::Kicker { .. }
                | CastingOption::Offspring(_)
                | CastingOption::Impending { .. }
                | CastingOption::Awaken { .. }
                | CastingOption::Rewritten { .. }
                | CastingOption::Evoke { .. }
                | CastingOption::Alternative { .. }
                | CastingOption::AlternativeFrom { .. }
                | CastingOption::Fuse
                | CastingOption::Prototype { .. }
                | CastingOption::Dash(_)
                | CastingOption::Warp { .. } => Capabilities::NONE,
            }
            | option.trigger().map_or(Capabilities::NONE, |(_, ability)| {
                Capability::CastResolutionTriggers.bit()
                    | body_capabilities(ability.body())
                    | facts_read_by(ability)
            })
    })
}
