//! Keyword abilities of a permanent that a cost paid as it was cast or as it entered decides:
//! blitz, whose permanent has haste and is sacrificed at the next end step, and echo, whose
//! permanent is sacrificed at its controller's next upkeep unless they pay the echo cost. Also
//! the sacrifice at the next cleanup step of a permanent cast at instant speed by its own text, and
//! the permission to cast a card from a zone using one named casting option, as "You may cast
//! this card from your graveyard using its blitz ability."

use crate::Ability;
use crate::characteristics::Keywords;
use crate::continuous::{LayerSpec, Modification};
use crate::cost::{CastingKind, Cost, OptionKind};
use crate::effect::build::{draw, if_then, sacrifice};
use crate::effect::{Amount, Condition, Effect, KeywordEffect, Objects, Players};
use crate::filter::Filter;
use crate::ids::{TurnStep, Zone, ZoneSet};
use crate::mana::ManaCost;
use crate::trigger::{Subject, Trigger, TriggerEvent};

use super::{AbilityKind, Behavior, OfKind};

/// When echo's ability triggers: "at the beginning of your upkeep".
pub(crate) static ECHO_TRIGGER: Trigger = Trigger::step(TurnStep::Upkeep, Players::You);

/// "If this permanent's blitz cost was paid".
static BLITZ_PAID: Condition = Condition::Paid(CastingKind::Blitz);

/// What echo's ability does: "sacrifice it unless you pay [cost]", with the ability's cost.
static ECHO_EFFECT: Effect = Effect::Keyword(&KeywordEffect::Echo);

impl Ability {
    /// Blitz's ability on the battlefield ([CR 702.152a]): "As long as this permanent's blitz
    /// cost was paid, it has haste". The face also lists
    /// [`crate::CastingOption::Blitz`], whose resolution trigger is [`Ability::BLITZ_SACRIFICE`],
    /// and [`Ability::BLITZ_DRAW`]. Tenacious Underdog, Jaxis, the Troublemaker and Riveteers
    /// Requisitioner have it.
    ///
    /// [CR 702.152a]: https://yawgatog.com/resources/magic-rules/#R702152a
    pub const fn blitz() -> Ability {
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Paid(CastingKind::Blitz)),
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        })
    }

    /// Blitz's dies trigger ([CR 702.152a]): "As long as this permanent's blitz cost was paid,
    /// it has ... 'When this permanent is put into a graveyard from the battlefield, draw a
    /// card.'" The rules ask whether the cost was paid of the permanent as it last existed on
    /// the battlefield, so a creature cast for its mana cost draws nothing. It triggers
    /// however the creature dies, the end step's sacrifice included.
    ///
    /// [CR 702.152a]: https://yawgatog.com/resources/magic-rules/#R702152a
    pub const BLITZ_DRAW: Ability = Ability::triggered(&Trigger::DIES)
        .only_if(&BLITZ_PAID)
        .effect(&draw(Players::You, 1));

    /// The dies trigger of a blitz that a rule change gives a spell
    /// ([`crate::Governed::GrantBlitzAtManaCost`]), which only a creature whose spell was cast for
    /// that blitz is given: "When this creature dies, draw a card." It asks for no cost, because the
    /// creature may print a blitz too, whose own abilities ask about payments for that one alone
    /// ([CR 702.152b]): "If a permanent has multiple instances of blitz, each one refers only to
    /// payments made for that blitz ability as the spell was cast, not to any payments made for other
    /// instances of blitz."
    ///
    /// [CR 702.152b]: https://yawgatog.com/resources/magic-rules/#R702152b
    pub const GIVEN_BLITZ_DRAW: Ability =
        Ability::triggered(&Trigger::DIES).effect(&draw(Players::You, 1));

    /// Whether this is [`Ability::GIVEN_BLITZ_DRAW`].
    pub const fn is_given_blitz_draw(&self) -> bool {
        matches!(self.kind(), AbilityKind::Triggered)
            && matches!(
                (self.trigger(), self.condition(), self.body()),
                (
                    Some(Trigger {
                        event: TriggerEvent::Dies,
                        subject: Subject::This,
                        ..
                    }),
                    None,
                    Behavior::Data(Effect::Draw {
                        player: Players::You,
                        count: Amount::Fixed(1),
                    }),
                )
            )
    }

    /// The delayed ability that a spell cast for its blitz cost creates as it resolves
    /// ([CR 702.152a]): "If this spell's blitz cost was paid, sacrifice the permanent this
    /// spell becomes at the beginning of the next end step". It sacrifices only that object,
    /// and only while it is still on the battlefield (see CR 400.7).
    ///
    /// [CR 702.152a]: https://yawgatog.com/resources/magic-rules/#R702152a
    pub const BLITZ_SACRIFICE: Ability = Ability::triggered(
        &Trigger::step(TurnStep::End, Players::EachPlayer).next(),
    )
    .effect(&if_then(
        Condition::OnBattlefield(Objects::TriggeredOn),
        &sacrifice(Objects::TriggeredOn),
    ));

    /// The delayed ability of a spell cast with [`crate::CastingOption::FlashUntilCleanup`]: "You
    /// may cast this spell as though it had flash. If you cast it any time a sorcery couldn't have
    /// been cast, the controller of the permanent it becomes sacrifices it at the beginning of the
    /// next cleanup step." Whoever controls the permanent by then sacrifices it, and one that left
    /// the battlefield and returned is a new object (see CR 400.7). Players get priority in that
    /// cleanup step, and another follows it (see CR 514.3a). Lightning Reflexes.
    pub const FLASH_SACRIFICE: Ability =
        Ability::triggered(&Trigger::step(TurnStep::Cleanup, Players::EachPlayer).next()).effect(
            &sacrifice(Objects::Matching(&Objects::TriggeredOn, Filter::Any)),
        );

    /// Echo ([CR 702.30a]): "Echo is a triggered ability. “Echo [cost]” means “At the beginning
    /// of your upkeep, if this permanent came under your control since the beginning of your
    /// last upkeep, sacrifice it unless you pay [cost].”" The ability holds the cost, which its
    /// effect ([`KeywordEffect::Echo`]) reads as it resolves, and the intervening "if" is
    /// [`Condition::EchoDue`]. Avalanche Riders, Deranged Hermit and Karmic Guide have it.
    ///
    /// [CR 702.30a]: https://yawgatog.com/resources/magic-rules/#R70230a
    pub const fn echo(cost: ManaCost) -> Ability {
        Self::echo_cost(Cost::mana(cost))
    }

    /// Echo ([CR 702.30a]) with any cost, such as a discard (Rakdos Headliner).
    ///
    /// [CR 702.30a]: https://yawgatog.com/resources/magic-rules/#R70230a
    pub const fn echo_cost(cost: Cost) -> Ability {
        Ability {
            of_kind: OfKind::Echo,
            cost,
            ..Ability::triggered(&ECHO_TRIGGER)
                .only_if(&Condition::EchoDue)
                .effect(&ECHO_EFFECT)
        }
    }

    /// Whether this is echo's ability ([`Ability::echo`]), whatever its cost.
    pub const fn is_echo(&self) -> bool {
        matches!(self.of_kind, OfKind::Echo)
    }

    /// "You may cast this card from your graveyard using its blitz ability": permission to cast
    /// the card from `zone` only with its casting option of kind `option`, paying that option's
    /// cost rather than its mana cost. Tenacious Underdog (blitz), Brokkos, Apex of Forever
    /// (mutate), Detective's Phoenix (bestow) and Timeline Culler (warp) have one.
    pub const fn cast_self_using(zone: Zone, option: OptionKind) -> Ability {
        Ability {
            of_kind: OfKind::CastSelfUsing(zone, option),
            zones: ZoneSet::of(zone),
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// "You may play this card from your graveyard" (or the other named zone), of a land card:
    /// permission to play it from `zone` as a land play ([CR 116.2a]): "To play a land, a
    /// player puts that land onto the battlefield from the zone it was in (usually that
    /// player’s hand)." It changes no timing and no number of land plays.
    /// [`Ability::only_if`] restricts it to positions where a condition holds.
    ///
    /// [CR 116.2a]: https://yawgatog.com/resources/magic-rules/#R1162a
    pub const fn play_self_from(zone: Zone) -> Ability {
        Ability {
            of_kind: OfKind::PlaySelfFrom(zone),
            zones: ZoneSet::of(zone),
            ..Ability::of(AbilityKind::Static)
        }
    }

    /// Mayhem without a cost ([CR 702.187c]): "“Mayhem” without a cost means “You may play this
    /// card from your graveyard if you discarded it this turn.”"
    ///
    /// [CR 702.187c]: https://yawgatog.com/resources/magic-rules/#R702187c
    pub const MAYHEM_LAND: Ability =
        Ability::play_self_from(Zone::Graveyard).only_if(&Condition::DISCARDED_THIS_TURN);

    /// The zone from which this ability lets its own land card be played.
    pub const fn self_play_zone(&self) -> Option<Zone> {
        if let OfKind::PlaySelfFrom(zone) = self.of_kind {
            Some(zone)
        } else {
            None
        }
    }

    /// The zone and the casting option of [`Ability::cast_self_using`].
    pub const fn self_cast_using(&self) -> Option<(Zone, OptionKind)> {
        if let OfKind::CastSelfUsing(zone, option) = self.of_kind {
            Some((zone, option))
        } else {
            None
        }
    }
}
