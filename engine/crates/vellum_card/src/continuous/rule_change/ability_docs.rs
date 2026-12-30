//! The full rules of the variants of [`Governed`] about activating abilities,
//! countering spells, preventing damage and what happens to a player, one section for each
//! variant. The module holds no code: the variants' doc comments link here so that the enum
//! stays short.
//!
//! # `ActivateAbilities`
//!
//! Activating the activated abilities of the sources these name, as "Activated
//! abilities of sources with the chosen name can't be activated unless they're mana
//! abilities." and "Activated abilities of artifacts can't be activated." say
//! ([CR 602.5]): "A player can't begin to activate an ability that's prohibited from
//! being activated." With `mana_abilities` false, mana abilities are the exception; with
//! it true, they are stopped too.
//!
//! With [`When::Never`], never. With [`When::OnlyOnOwnTurn`], of [`AbilitySources::Any`] with
//! `mana_abilities` true, "players can activate abilities only during their own turns": each
//! player the change names is stopped while another player is the active player.
//!
//! # `ActivateAbilitiesOf`
//!
//! "Its activated abilities can't be activated."
//!
//! Activating the activated abilities of the permanents these name, mana abilities among
//! them, as "Its activated abilities can't be activated for as long as it remains tapped."
//! says ([CR 602.5]): "A player can't begin to activate an ability that's prohibited from
//! being activated." Only a resolving effect starts it, on each permanent it names, so it
//! follows those permanents whatever becomes of its source. Made with [`When::Never`] for
//! [`Players::EachPlayer`]. Braided Net.
//!
//! # `ActivateAbilitiesExceptManaAndLoyalty`
//!
//! Activating other than mana and loyalty.
//!
//! Activating these sources' activated abilities but their mana and loyalty abilities, as
//! "can't activate abilities that aren't mana abilities or loyalty abilities" says (see
//! CR 602.5). Made with [`When::Never`], of [`AbilitySources::Any`]. Overwhelming Splendor.
//!
//! # `ActivateTapAbilities`
//!
//! "Their activated abilities with {T} in their costs can't be activated." ([CR 602.5]): "A player
//! can't begin to activate an ability that's prohibited from being activated." Mana abilities are
//! among them, and so are abilities that an effect gave the permanent. {Q} is not {T}, and a cost
//! that taps other permanents, such as crew, has no {T} in it either ([CR 107.5]). The sources are
//! the permanent an Aura is attached to ([`AbilitySources::AttachedTo`]) or the permanents a filter
//! accepts ([`AbilitySources::Matching`]). Made with [`When::Never`] for [`Players::EachPlayer`] by a
//! static ability. Serra Bestiary.
//!
//! # `Counter`
//!
//! Countering these spells ([CR 701.6a]): "To counter a spell or ability means to cancel
//! it, removing it from the stack." With [`When::Never`], "that spell can't be
//! countered". With [`Objects::This`], the rule applies to counter attempts by any
//! player. With [`Objects::All`] on the stack, the named players control the protected
//! spells. A spell or ability may still target a protected spell.
//!
//! # `CounterAny`
//!
//! Countering any spell or ability, as "Spells and abilities can't be countered." says
//! ([CR 701.6a]): "To counter a spell or ability means to cancel it, removing it from the
//! stack." Made with [`When::Never`], and the players control the protected spells and
//! abilities. One with no legal target left still doesn't resolve ([CR 608.2b]), because
//! the rules remove it and nothing counters it.
//!
//! # `PreventDamage`
//!
//! Preventing damage. With `When::Never` for each player, "Damage can't be prevented"
//! (see [CR 615.12]). This also stops protection from preventing damage. Protection's
//! targeting restrictions still apply (see [CR 702.16b]). With `combat_only`, only combat
//! damage: Frenzied Baloth's "Combat damage can't be prevented."
//!
//! # `PreventDamageBy`
//!
//! "Damage dealt by [source] can't be prevented."
//!
//! With [`When::Never`], "[Combat] damage that would be dealt by [source] can't be prevented"
//! (see CR 615.12). With [`When::AsUsual`], "Prevent all [combat] damage that would be dealt
//! by [source]" (see CR 615.1a). Only matching sources qualify. The static ability's
//! controller is "you" in the filter.
//!
//! # `DamageSourceIsColorless`
//!
//! "Black and/or red permanents and spells are colorless sources of damage." With
//! [`When::AsUsual`] for each player. Whatever asks what color the source of some damage is reads no
//! color of a permanent or spell that the filter accepts, whatever other colors it has
//! ([CR 105.2]: "An object can be one or more of the five colors, or it can be no color at all."):
//! protection from a color as far as it prevents damage (see CR 702.16e), effects that prevent,
//! change or redirect damage from sources of a color, and the choice of a source of a color. The
//! object keeps its colors for all else, such as targeting, blocking and an ability that triggers
//! when a source of a color deals damage or a count of the damage that sources of a color dealt. A source that has left is judged as it last was, and a
//! card in another zone is neither a permanent nor a spell. Ghostly Flame.
//!
//! # `Player`
//!
//! What [`PlayerRules`] names, of the players themselves.
//!
//! The players themselves: what [`PlayerRules`] names, as "your life total can't change and
//! you gain protection from everything" says. Made with [`When::AsUsual`]: the change is to
//! the players, not to when they do something.
//!
//! # `MaximumHandSize`
//!
//! "Your maximum hand size is reduced by four."
//!
//! A numerical hand limit or adjustment, as on Recycle or Thought Devourer.
//! Use with [`When::AsUsual`]. Each copy applies separately.
//! See [CR 613.11](https://yawgatog.com/resources/magic-rules/#R61311):
//! "All other such effects are applied in timestamp order."
//!
//! # `TriggersAgain`
//!
//! "If a triggered ability of an Ally you control triggers, that ability triggers an
//! additional time.", which [`TriggerSources`] describes. Made with [`When::AsUsual`].
//!
//! # `GetCounters`
//!
//! "You can't get additional poison counters this turn."
//!
//! Getting counters of this kind (see CR 122.1). With [`When::Never`], "you can't get
//! additional poison counters this turn", which a resolving effect or a replacement starts.
//!
//! # `CantUntap`
//!
//! These permanents can't become untapped (see CR 101.2): the ability's own, the enchanted one,
//! or those a resolved effect names, with [`When::AsUsual`].
//!
//! [CR 105.2]: https://yawgatog.com/resources/magic-rules/#R1052
//! [CR 107.5]: https://yawgatog.com/resources/magic-rules/#R1075
//! [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
//! [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
//! [CR 615.12]: https://yawgatog.com/resources/magic-rules/#R61512
//! [CR 701.6a]: https://yawgatog.com/resources/magic-rules/#R7016a
//! [CR 702.16b]: https://yawgatog.com/resources/magic-rules/#R70216b
//!
//! # `OfPermanents`
//!
//! What [`PermanentRule`] says of these permanents, for "you", with [`When::AsUsual`].

// The names that the sections link to.
#[cfg(doc)]
use super::PermanentRule;
#[cfg(doc)]
use super::{AbilitySources, Governed, TriggerSources, When};
#[cfg(doc)]
use crate::continuous::PlayerRules;
#[cfg(doc)]
use crate::effect::{Objects, Players};
