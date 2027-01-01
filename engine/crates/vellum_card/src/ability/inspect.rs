//! Inspection queries on an [`Ability`]'s body: what resolving it may do or read.

use super::{Ability, Behavior, NEEDY};
use crate::DamageInstruction;
use crate::RuleChange;
use crate::effect::{Drawers, Effect, Objects};
use crate::index::SpecIx;
use crate::target::{Takes, TargetKind};

impl Ability {
    /// Visits the rule change named by this ability and any additional changes its
    /// instructions start, in order, those of its modes too.
    pub fn try_for_each_rule<E>(
        &self,
        mut visit: impl FnMut(&'static RuleChange) -> Result<(), E>,
    ) -> Result<(), E> {
        let mut visit = |rule: &'static RuleChange| {
            visit(rule)?;
            (rule.what.prices_exiled_casts()).map_or(Ok(()), &mut visit)
        };
        let first = self.rule();
        if let Some(first) = first {
            visit(first)?;
        }
        // The spell starts it as it resolves, and no instruction says so (see CR 702.50a).
        if self.is_epic() {
            visit(&super::EPIC_LOCK)?;
        }
        for effect in self.data_effects() {
            effect.try_for_each_started_rule(|rule| {
                if first.is_some_and(|first| core::ptr::eq(rule, first)) {
                    Ok(())
                } else {
                    visit(rule)
                }
            })?;
        }
        Ok(())
    }

    /// Whether this is a static ability of a spell, as "This spell costs {1} less to cast" is.
    /// A spell ability is on the stack too, but the rule change it starts as it resolves
    /// ([`crate::Effect::ChangeRule`]) does nothing to the spell being cast.
    pub const fn is_static_on_the_stack(&self) -> bool {
        matches!(self.kind(), super::AbilityKind::Static)
            && self.zones().contains(crate::Zone::Stack)
    }

    /// Whether this is a static ability of a spell that changes what other spells cost, as "As
    /// long as this spell is on the stack, spells that target it cost {2} more to cast." does: it
    /// works on the stack, and its rule is for the spells that target the object with it. Any
    /// other on-stack cost ability is about its own spell alone.
    pub fn taxes_spells_that_target_it(&self) -> bool {
        self.is_static_on_the_stack()
            && matches!(
                self.rule().map(|rule| rule.what),
                Some(crate::Governed::SpellCosts {
                    spells: crate::Filter::Targets {
                        what: &crate::Recipients::Permanents(crate::Objects::This),
                        ..
                    },
                    ..
                })
            )
    }

    /// Whether resolving this from the stack may ask a player to choose ([`Ability::asks`]). A mana
    /// ability is there only as a copy, whose player chooses the kinds of its mana as it resolves.
    #[inline]
    pub const fn asks_from_stack(&self) -> bool {
        matches!(self.kind(), crate::AbilityKind::Mana) || self.asks()
    }

    /// Whether resolving this may ask a player to choose: what its effect data says
    /// ([`Effect::asks`]), or for a Rust body, which nothing can read, what its registration
    /// says ([`super::Says::asks`]).
    pub const fn asks(&self) -> bool {
        if let Some(modal) = self.modes() {
            if let Some(shared) = modal.shared
                && shared.asks()
            {
                return true;
            }
            let mut i = 0;
            while i < modal.modes.len() {
                if modal.modes[i].effect.asks() {
                    return true;
                }
                i += 1;
            }
            return false;
        }
        match self.body {
            Behavior::Data(effect) => effect.asks(),
            Behavior::Custom(custom) => custom.says().asks,
        }
    }

    /// Which players resolving this may make draw a card: what its effect data says
    /// ([`Effect::drawers`]), and any player for a Rust body, which nothing can read.
    pub fn drawers(&self) -> Drawers {
        if let Some(modal) = self.modes() {
            let shared = modal.shared.map_or(Drawers::Nobody, Effect::drawers);
            return modal
                .modes
                .iter()
                .fold(shared, |all, mode| all.or(mode.effect.drawers()));
        }
        match self.body {
            Behavior::Data(effect) => effect.drawers(),
            Behavior::Custom(_) => Drawers::Anyone,
        }
    }

    /// Whether resolving this may put a permanent onto the battlefield other than as the
    /// resolving permanent spell: what its effect data says ([`Effect::may_enter_permanent`]),
    /// and always for a Rust body, which nothing can read.
    pub fn may_enter_permanent(&self) -> bool {
        if let Some(modal) = self.modes() {
            return modal.shared.is_some_and(Effect::may_enter_permanent)
                || modal
                    .modes
                    .iter()
                    .any(|mode| mode.effect.may_enter_permanent());
        }
        match self.body {
            Behavior::Data(effect) => effect.may_enter_permanent(),
            Behavior::Custom(_) => true,
        }
    }

    /// Whether the effect creates a token copy of this ability's own permanent.
    pub fn copies_permanent_source(&self) -> bool {
        matches!(self.body, Behavior::Data(effect) if effect.any(&|instruction| {
            matches!(
                instruction,
                Effect::CreateCopies { of: Objects::This, .. }
                    | Effect::Keyword(
                        crate::effect::KeywordEffect::Myriad
                            | crate::effect::KeywordEffect::Mobilize { .. },
                    )
            )
        }))
    }

    /// Whether the effect deals damage to "the player or planeswalker it's attacking"
    /// ([`Recipients::AttackedBy`](crate::Recipients::AttackedBy)).
    pub fn names_attacked(&self) -> bool {
        matches!(self.body, Behavior::Data(effect) if effect.any(&|instruction| {
            matches!(
                instruction,
                Effect::DealDamage {
                    to: crate::Recipients::AttackedBy(_),
                    ..
                } | Effect::Damage(DamageInstruction::DealDamageFrom {
                    to: crate::Recipients::AttackedBy(_),
                    ..
                })
            )
        }))
    }

    /// Whether the ability says "defending player" ([`Players::DefendingPlayer`](crate::Players)) of
    /// a creature that dealt combat damage
    /// ([`Trigger::finds_defending_player`](crate::Trigger::finds_defending_player)).
    pub fn names_defender_of_damage(&self) -> bool {
        if !(self.trigger()).is_some_and(crate::Trigger::finds_defending_player) {
            return false;
        }
        let mut named = false;
        self.walk(&mut |node| {
            named |= matches!(node, crate::Node::Players(crate::Players::DefendingPlayer));
        });
        named
    }

    /// Whether the ability triggers apart for each player attacked
    /// ([`Trigger::is_about_the_attacked_player`](crate::Trigger::is_about_the_attacked_player))
    /// and names that player, as "that player", "defending player" or whose permanent it targets.
    /// The triggers of one that names nobody are all alike, whomever each is about.
    pub fn names_the_attacked_player(&self) -> bool {
        if !(self.trigger()).is_some_and(crate::Trigger::is_about_the_attacked_player) {
            return false;
        }
        let theirs = |targets: &[crate::TargetSpec]| {
            targets
                .iter()
                .any(|spec| spec.whose_carried || spec.attacking_carried)
        };
        let mut named = theirs(self.targets())
            || (self.modes()).is_some_and(|modal| modal.modes.iter().any(|m| theirs(m.targets)));
        self.walk(&mut |node| {
            named |= matches!(
                node,
                crate::Node::Players(crate::Players::ThatPlayer | crate::Players::DefendingPlayer)
            );
        });
        named
    }

    /// Whether this is an ability of "whenever [a permanent] enters", any player's, that refers to
    /// the player who controlled the permanent as [`crate::Players::ThatPlayer`], in its effect, its
    /// targets or its condition.
    pub fn names_the_entrants_controller(&self) -> bool {
        if !(self.trigger()).is_some_and(|trigger| {
            matches!(trigger.event, crate::TriggerEvent::Enters)
                && matches!(trigger.whose, crate::Players::EachPlayer)
                && !trigger.batched
        }) {
            return false;
        }
        let mut named = false;
        self.walk(&mut |node| {
            named |= matches!(
                node,
                crate::Node::Players(crate::Players::ThatPlayer | crate::Players::YouAndThatPlayer)
            );
        });
        named
    }

    /// Whether the effect creates a token copy of the object this ability triggered on
    /// ([`Objects::TriggeredOn`]), or has a permanent become a copy of it.
    pub fn copies_triggered_on(&self) -> bool {
        matches!(self.body, Behavior::Data(effect) if effect.any(&|instruction| {
            matches!(
                instruction,
                Effect::CreateCopies {
                    of: Objects::TriggeredOn | Objects::TriggeringSpellTarget,
                    ..
                } | Effect::BecomeCopy {
                    of: Objects::TriggeredOn,
                    ..
                }
            )
        }))
    }

    /// Whether the effect creates a token copy of an object this ability carries
    /// ([`Objects::Carried`]).
    pub fn copies_carried(&self) -> bool {
        matches!(self.body, Behavior::Data(effect) if effect.any(&|instruction| {
            matches!(instruction, Effect::CreateCopies { of: Objects::Carried, .. })
        }))
    }

    /// Whether the effect makes a delayed ability that carries what this ability triggered on:
    /// "At the beginning of the next end step, create a token that's a copy of that artifact."
    pub fn delays_over_trigger(&self) -> bool {
        matches!(self.body, Behavior::Data(effect) if effect.any(&|instruction| {
            matches!(instruction, Effect::Delay { object: Some(Objects::TriggeredOn), .. })
        }))
    }

    /// Whether a resolution may have a player keep a land that it would never sacrifice unchosen,
    /// as Tragic Arrogance offers an artifact land among the artifacts and then has each player
    /// sacrifice the unchosen nonland permanents. Keeping such a land keeps nothing else.
    pub fn spares_unchosen_lands(&self) -> bool {
        matches!(self.body, Behavior::Data(effect) if effect.any(&|instruction| {
            matches!(
                instruction,
                Effect::Choice(crate::ChoiceEffect::ChooseByTypeSacrificeRest {
                    among: crate::Filter::Not(crate::Filter::Types(spared)),
                    ..
                }) if spared.intersects(crate::Types::LAND)
            )
        }))
    }

    /// Whether two players take turns to exile the cards of a hand as it resolves
    /// ([`ChoiceEffect::AlternateExileFromHand`](crate::ChoiceEffect::AlternateExileFromHand)),
    /// which makes each of those picks no cost.
    pub fn exiles_in_turns(&self) -> bool {
        matches!(self.body, Behavior::Data(effect) if effect.any(&|instruction| {
            matches!(
                instruction,
                Effect::Choice(crate::ChoiceEffect::AlternateExileFromHand { .. })
            )
        }))
    }

    /// Whether several players each pick a permanent in secret as it resolves
    /// ([`ChoiceEffect::SecretSelections`](crate::ChoiceEffect::SecretSelections),
    /// [`ChoiceEffect::SecretCreaturePair`](crate::ChoiceEffect::SecretCreaturePair)).
    pub fn selects_in_secret(&self) -> bool {
        matches!(self.body, Behavior::Data(effect) if effect.any(&|instruction| {
            matches!(
                instruction,
                Effect::Choice(
                    crate::ChoiceEffect::SecretSelections { .. }
                        | crate::ChoiceEffect::SecretCreaturePair
                )
            )
        }))
    }

    /// Whether this body can suspend resolution to play a new game.
    pub const fn starts_subgame(&self) -> bool {
        if let Some(modal) = self.modes() {
            if let Some(shared) = modal.shared
                && shared.starts_subgame()
            {
                return true;
            }
            let mut i = 0;
            while i < modal.modes.len() {
                if modal.modes[i].effect.starts_subgame() {
                    return true;
                }
                i += 1;
            }
            return false;
        }
        match self.body {
            Behavior::Custom(custom) => custom.says().starts_subgame,
            Behavior::Data(effect) => effect.starts_subgame(),
        }
    }

    /// The objects its effect needs one of to do anything, where the game can be asked for
    /// them before the ability is activated ([`Effect::needs`]): the cards exiled with its
    /// source, say, and not a target or what an instruction did. With none of them,
    /// activating it is legal all the same
    /// ([CR 602.2](https://yawgatog.com/resources/magic-rules/#R6022): "To activate an
    /// ability is to put it onto the stack and pay its costs"), and paying its cost still
    /// changes the game, so full control and the exact stops offer it. No player under the
    /// smart stops is offered it, search and rollouts included: every line stays legal, since
    /// a player may always pass instead
    /// ([CR 117.3d](https://yawgatog.com/resources/magic-rules/#R1173d)). A Rust body is
    /// code, which nothing can read.
    #[inline]
    pub const fn needs(&self) -> Option<Objects> {
        match self.body {
            Behavior::Data(effect) if self.flags & NEEDY != 0 => effect.needs(),
            Behavior::Data(_) | Behavior::Custom(_) => None,
        }
    }

    /// The mana its controller must pay as it resolves for it to do anything
    /// ([`Effect::rests_on`]): "you may pay {1}{C}. If you do, gain control of target
    /// creature". While they can't pay it, the targets it announces as it goes on the stack
    /// change nothing it does, so the engine may choose them for a player it hides pointless
    /// choices from. A Rust body is code, which nothing can read.
    #[inline]
    pub const fn rests_on(&self) -> Option<crate::ManaCost> {
        match self.body {
            Behavior::Data(effect) => effect.rests_on(),
            Behavior::Custom(_) => None,
        }
    }

    /// Whether this takes what is chosen for its `target`th instance of the word "target"
    /// from its controller in the way `how` names, a permanent removed from the battlefield
    /// or a spell countered: what its effect data does to a target that may be one
    /// ([`Effect::takes`]), or for a Rust body what its registration says
    /// ([`super::Says::takes`]).
    pub fn takes_target(&self, target: SpecIx, how: Takes) -> bool {
        let Some(spec) = self.targets().get(target.index()) else {
            return false;
        };
        match self.body {
            Behavior::Data(effect) => {
                let may_be = match how {
                    Takes::Removal => matches!(
                        spec.kind,
                        TargetKind::Permanent
                            | TargetKind::PermanentOrGraveyardCard
                            | TargetKind::PermanentOrExiledCard
                    ),
                    Takes::Counter => {
                        spec.kind == TargetKind::Spell || spec.kind.abilities().is_some()
                    }
                };
                (may_be
                    || matches!(
                        spec.kind,
                        TargetKind::SpellOrPermanent | TargetKind::SpellPermanentOrGraveyardCard
                    ))
                    && effect.takes(target, how)
            }
            Behavior::Custom(custom) => {
                custom.says().takes.get(target.index()).copied().flatten() == Some(how)
            }
        }
    }

    /// Whether this ability helps or harms what is chosen for its `target`th instance of the
    /// word "target", read from its effect data (and, for Aura spells and Equip abilities, the
    /// static abilities of `face` affecting what it attaches to). Returns `None` for neutral,
    /// mixed, or unrecognized effects.
    pub fn target_tone(
        &self,
        target: SpecIx,
        face: Option<&crate::Face>,
    ) -> Option<crate::TargetTone> {
        let spec = self.targets().get(target.index())?;
        match self.body {
            Behavior::Data(effect) => {
                if let Some(tone) = effect.target_tone(target, spec.kind) {
                    return Some(tone);
                }
                let is_aura_spell = self.kind() == crate::AbilityKind::Spell
                    && matches!(*effect, crate::Effect::Sequence(&[]));
                if (is_aura_spell || crate::effect::attaches_this_to(effect, target))
                    && let Some(face) = face
                {
                    return crate::effect::attached_face_tone(face);
                }
                None
            }
            Behavior::Custom(custom) => custom
                .says()
                .takes
                .get(target.index())
                .copied()
                .flatten()
                .map(|_| crate::TargetTone::Harmful),
        }
    }

    /// Whether it triggers as its own source enters the battlefield.
    pub const fn triggers_as_this_enters(&self) -> bool {
        matches!(
            self.trigger(),
            Some(crate::Trigger {
                subject: crate::Subject::This,
                event: crate::TriggerEvent::Enters,
                ..
            })
        )
    }

    /// Whether its effect or its cost names the permanent that granted it
    /// ([`Objects::Granter`], [`crate::CostPart::Granter`]).
    pub fn names_granter(&self) -> bool {
        self.names(|objects| matches!(objects, Objects::Granter))
    }

    /// Whether its effect names what the spell it triggered on targets
    /// ([`Objects::TriggeringSpellTarget`]).
    pub fn names_triggering_spell_target(&self) -> bool {
        self.names(|objects| matches!(objects, Objects::TriggeringSpellTarget))
    }

    /// Whether it names the object it triggered on ([`Objects::TriggeredOn`],
    /// [`Objects::TriggeredOnIn`]).
    pub fn names_triggered_object(&self) -> bool {
        self.names(|objects| matches!(objects, Objects::TriggeredOn | Objects::TriggeredOnIn(_)))
    }

    /// Whether its effect names the source of the damage it triggered on
    /// ([`Objects::TriggeredDealer`]).
    pub fn names_triggered_dealer(&self) -> bool {
        self.trigger().is_some_and(crate::Trigger::names_dealer)
            && self.names(|objects| matches!(objects, Objects::TriggeredDealer))
    }

    /// Whether its effect names what its source is attached to ([`Objects::AttachedTo`]).
    pub fn names_attached(&self) -> bool {
        self.names(|objects| matches!(objects, Objects::AttachedTo))
    }

    /// "Whenever you cast a spell that targets one or more creatures you control, put that many
    /// +1/+1 counters on this": whether its effect reads how many of them the spell targeted as it
    /// was cast ([`crate::Trigger::counted_targets`]).
    pub fn counts_spell_targets(&self) -> bool {
        if (self.trigger()).is_none_or(|trigger| trigger.counted_targets().is_none()) {
            return false;
        }
        let mut reads = false;
        self.walk(&mut |node| {
            reads |= matches!(node, crate::Node::Amount(crate::Amount::Carried));
        });
        reads
    }

    /// "Whenever one or more creature cards are put into your graveyard from anywhere, put that
    /// many +1/+1 counters on this creature": the batch carries how many cards it moved
    /// ([`crate::Amount::Carried`]).
    pub const fn counts_put_into_graveyard(&self) -> bool {
        matches!(
            self.trigger(),
            Some(trigger) if trigger.batched
                && matches!(
                    trigger.event,
                    crate::TriggerEvent::PutIntoGraveyard { .. }
                        | crate::TriggerEvent::PutIntoGraveyardFrom(_)
                )
        ) && self.condition().is_none()
            && self.targets().is_empty()
            && self.modes().is_none()
            && matches!(
                self.body(),
                Behavior::Data(Effect::AddCounters {
                    objects: Objects::This,
                    count: crate::Amount::Carried,
                    ..
                })
            )
    }

    /// "Whenever one or more cards are put into exile from your graveyard, put that many
    /// +1/+1 counters on this creature": the batch carries how many cards it moved
    /// ([`crate::Amount::Carried`]), so a card that has left exile since still counts.
    pub const fn counts_exiled(&self) -> bool {
        matches!(self.trigger(), Some(trigger) if trigger.is_batched_exile())
            && self.condition().is_none()
            && self.targets().is_empty()
            && self.modes().is_none()
            && matches!(
                self.body(),
                Behavior::Data(Effect::AddCounters {
                    objects: Objects::This,
                    count: crate::Amount::Carried,
                    ..
                })
            )
    }

    /// "Whenever one or more cards are put into your graveyard from your library, each opponent
    /// loses 1 life for each card type among those cards": the batch is counted as it arrives,
    /// so a card that has left since still counts (see CR 608.2h).
    pub fn counts_card_types_of_the_batch(&self) -> bool {
        matches!(
            self.trigger(),
            Some(trigger) if trigger.batched
                && matches!(
                    trigger.event,
                    crate::TriggerEvent::PutIntoGraveyard { .. }
                        | crate::TriggerEvent::PutIntoGraveyardFrom(_)
                )
        ) && matches!(
            self.body(),
            Behavior::Data(&Effect::LoseLife {
                amount: crate::Amount::Distinct(crate::Quality::CardType, &Objects::TriggeredOn),
                ..
            })
        )
    }

    /// "Whenever one or more ... enter, put that many counters on this creature", or "this
    /// creature deals that much damage to each opponent".
    /// The batch carries one number. Keep this form unconditional so it cannot also
    /// ask how much mana was spent on the entrants.
    pub const fn counts_entrants(&self) -> bool {
        matches!(self.trigger(), Some(trigger) if trigger.is_batched_entry()
            && matches!(trigger.subject, crate::Subject::A(_)))
            && self.condition().is_none()
            && self.targets().is_empty()
            && self.modes().is_none()
            && matches!(
                self.body(),
                Behavior::Data(
                    Effect::AddCounters {
                        objects: Objects::This,
                        count: crate::Amount::Carried,
                        ..
                    } | Effect::DealDamage {
                        to: crate::Recipients::Players(crate::Players::EachOpponent),
                        amount: crate::Amount::Carried,
                    }
                )
            )
    }

    /// Whether its effect names the permanents that a "one or more permanents enter" trigger is
    /// about: "for each of them, create a tapped token that's a copy of it"
    /// ([`Objects::Carried`]).
    pub fn names_entrants(&self) -> bool {
        self.trigger().is_some_and(crate::Trigger::is_batched_entry)
            && self.names(|objects| matches!(objects, Objects::Carried))
    }

    /// Whether its choosers pick permanents one after another and each is shown the earlier picks
    /// ([`crate::ChoiceEffect::ClaimFromNext`], [`crate::ChoiceEffect::EachChoosesByType`]).
    pub fn shows_earlier_picks(&self) -> bool {
        matches!(self.body(), Behavior::Data(effect) if effect.any(&|instruction| {
            matches!(
                instruction,
                Effect::Choice(
                    crate::ChoiceEffect::ClaimFromNext { .. }
                        | crate::ChoiceEffect::EachChoosesByType { .. }
                )
            )
        }))
    }

    /// Whether it has its controller choose one of the permanents that entered to copy
    /// ([`crate::ChoiceEffect::CreateCopyOfOne`]).
    pub fn copies_one_entrant(&self) -> bool {
        matches!(self.body(), Behavior::Data(effect) if effect.any(&|instruction| {
            matches!(
                instruction,
                Effect::Choice(crate::ChoiceEffect::CreateCopyOfOne { .. })
            )
        }))
    }

    /// Whether it may have a permanent become a copy of one of the printed cards that left a
    /// graveyard ([`crate::ChoiceEffect::MayCopyCardThatLeft`]).
    pub fn copies_card_that_left(&self) -> bool {
        self.copy_card_that_left_filter().is_some()
    }

    /// The filter of [`crate::ChoiceEffect::MayCopyCardThatLeft`], if this ability has one.
    pub fn copy_card_that_left_filter(&self) -> Option<crate::Filter> {
        let Behavior::Data(effect) = self.body() else {
            return None;
        };
        let found = core::cell::Cell::new(None);
        let _ = effect.any(&|instruction| {
            if let Effect::Choice(crate::ChoiceEffect::MayCopyCardThatLeft { matching, .. }) =
                instruction
            {
                found.set(Some(*matching));
                true
            } else {
                false
            }
        });
        found.get()
    }

    /// The spells of which it deals half the damage that one dealt
    /// ([`crate::ChoiceEffect::DealHalfOfSpellsDamage`]), if it does.
    pub fn halves_damage_of(&self) -> Option<&'static crate::Filter> {
        let Behavior::Data(effect) = self.body() else {
            return None;
        };
        let found = core::cell::Cell::new(None);
        let _ = effect.any(&|instruction| {
            if let Effect::Choice(crate::ChoiceEffect::DealHalfOfSpellsDamage { spells }) =
                instruction
            {
                found.set(Some(*spells));
            }
            found.get().is_some()
        });
        found.get()
    }

    /// Whether its effect reads the greatest mana value among the cards of the batch that left a
    /// graveyard ([`crate::Amount::GreatestMovedManaValue`]).
    pub fn reads_greatest_moved_mana_value(&self) -> bool {
        let mut reads = false;
        self.walk(&mut |node| {
            reads |= matches!(
                node,
                crate::Node::Amount(crate::Amount::GreatestMovedManaValue)
            );
        });
        reads
    }

    /// Whether its effect names one of the objects it carries apart from the others
    /// ([`Objects::CarriedPart`]).
    pub fn names_carried_part(&self) -> bool {
        self.names(|objects| matches!(objects, Objects::CarriedPart(_)))
    }

    /// Whether its effect names the cards that a "one or more ... are put into exile" trigger is
    /// about: "you may choose a creature card from among them" ([`Objects::Carried`]).
    pub fn names_exiled_batch(&self) -> bool {
        self.trigger().is_some_and(crate::Trigger::is_batched_exile)
            && self.names(|objects| matches!(objects, Objects::Carried))
    }

    /// Whether its effect names the cards that a "one or more ... die" trigger is about:
    /// "you may return one of them to the battlefield" ([`Objects::Carried`]).
    pub fn names_dying_batch(&self) -> bool {
        self.trigger().is_some_and(crate::Trigger::is_batched_dies)
            && self.names(|objects| matches!(objects, Objects::Carried))
    }

    /// Whether its intervening "if" or its effect reads the mana spent to cast what a "one or
    /// more permanents enter" trigger is about ([`crate::PaidAmount::ManaSpentOnEntrants`]).
    pub fn reads_mana_spent_on_entrants(&self) -> bool {
        let mut reads = false;
        self.walk(&mut |node| {
            reads |= matches!(
                node,
                crate::Node::Amount(crate::Amount::Paid(crate::PaidAmount::ManaSpentOnEntrants))
            );
        });
        reads
    }

    /// Whether it counts the players attacked this combat ([`crate::Amount::PlayersAttacked`]), in
    /// its effect or in what it may target, as melee and Custodi Soulcaller do.
    pub fn counts_players_attacked(&self) -> bool {
        let mut counts = false;
        self.walk(&mut |node| {
            counts |= matches!(node, crate::Node::Amount(crate::Amount::PlayersAttacked));
        });
        counts
    }

    /// Which of the permanents attached to the one whose death it triggers on its effect or its
    /// intervening "if" counts ([`crate::Amount::WereAttached`], with true), or which permanents
    /// its effect or targets count as it left ([`crate::Amount::WerePermanents`], with false).
    pub fn counts_as_it_left(&self) -> Option<(crate::Filter, bool)> {
        let mut counted = None;
        self.walk(&mut |node| {
            let found = match node {
                crate::Node::Amount(&crate::Amount::WereAttached(&filter)) => Some((filter, true)),
                crate::Node::Amount(&crate::Amount::WerePermanents(&filter)) => {
                    Some((filter, false))
                }
                crate::Node::Filter(_)
                | crate::Node::Amount(_)
                | crate::Node::Condition(_)
                | crate::Node::Objects(_)
                | crate::Node::Players(_)
                | crate::Node::PlacedCounter(_) => None,
            };
            if let Some(found) = found {
                debug_assert!(
                    counted.is_none_or(|other| other == found),
                    "an ability keeps one number, so it counts one kind of permanent"
                );
                counted = Some(found);
            }
        });
        counted
    }

    fn names(&self, which: impl Fn(&Objects) -> bool) -> bool {
        let mut found = false;
        self.walk(&mut |node| {
            if let crate::Node::Objects(objects) = node {
                found |= which(objects);
            }
        });
        found
    }

    /// Whether its effect, its intervening "if" or one of its targets reads what its cost took
    /// ([`Objects::Paid`]). A Rust body names nothing of the vocabulary.
    pub const fn names_paid(&self) -> bool {
        let targets = self.targets();
        let mut i = 0;
        while i < targets.len() {
            if targets[i].filter.excludes_tapped_as_cost() {
                return true;
            }
            i += 1;
        }
        if let Some(modal) = self.modes() {
            if let Some(shared) = modal.shared
                && shared.names_paid()
            {
                return true;
            }
            let mut i = 0;
            while i < modal.modes.len() {
                if modal.modes[i].effect.names_paid() {
                    return true;
                }
                i += 1;
            }
            return false;
        }
        let condition = match self.condition {
            Some(condition) => condition.names_paid(),
            None => false,
        };
        condition
            || match self.body {
                Behavior::Data(effect) => effect.names_paid(),
                Behavior::Custom(_) => false,
            }
    }
}
