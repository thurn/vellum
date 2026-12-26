//! Changes to the rules of the game rather than to objects' characteristics ([`RuleChange`]).

use crate::characteristics::Keywords;
use crate::cost::{CostKeyword, CostPart};
use crate::effect::{Amount, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::mana::{ManaColor, ManaCost};
use crate::{CounterKind, ZoneSet};

use super::PlayerRules;

mod ability_sources;
mod about;
mod another_cost;
mod assigns;
mod blocked_by;
mod cause;
pub mod combat_docs;
mod crew_power;
mod equip;
mod exiled;
mod hand_size;
mod named;
mod of_permanents;
mod record;
mod shared;
mod spell_cost;
mod when;
mod words;
pub use ability_sources::AbilitySources;
pub use about::Group;
pub use another_cost::GraveyardCasts;
pub use assigns::Assigns;
pub use blocked_by::BlockedBy;
pub use cause::{TriggerCause, TriggerSources};
pub use crew_power::CrewPower;
pub use equip::EquipRule;
pub use exiled::ExiledCasts;
pub use hand_size::HandSize;
pub use named::Named;
pub use of_permanents::PermanentRule;
pub use record::RuleChange;
pub use shared::{CANT_BE_COUNTERED, DETAINED, GOADED, NEXT_SPELL_COSTS_LESS, NEXT_SPELL_HAS};
pub(crate) use shared::{next_spell_costs_less_rule, next_spell_has_rule};
pub use spell_cost::{AFFINITY_FOR_ARTIFACTS, SpellCost};
pub use when::When;
pub use words::payment_keyword;

/// What a [`RuleChange`] governs the timing of.
#[derive(Clone, Copy, Debug)]
pub enum Governed {
    /// Casting the spells a filter accepts, read of each spell's own characteristics.
    CastSpells(Filter),
    /// Each affected player may cast at most `limit` matching spells per turn.
    SpellCap { spells: Filter, limit: u8 },
    /// Venturing into the dungeon ([CR 701.49]), more than this many times in a turn. With
    /// [`When::Never`], "Each opponent can't venture into the dungeon more than once each turn.":
    /// each further instruction to venture does nothing. The ventures of the turn count from its
    /// beginning, also those made before the change began, and so does venturing into Undercity.
    /// Keen-Eared Sentry says it.
    ///
    /// [CR 701.49]: https://yawgatog.com/resources/magic-rules/#R70149
    VentureCap(u8),
    /// Casting the spells with the card name the permanent with the ability chose as it
    /// entered, as Meddling Mage's "Spells with the chosen name can't be cast." and
    /// Nevermore's say ([CR 601.3]): "A player can begin to cast a spell only if a rule or
    /// effect allows that player to cast it and no rule or effect prohibits that player from
    /// casting it." The name is read of the face being cast.
    ///
    /// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
    CastNamed(Named),
    /// Taking a named step. With [`When::Never`], each affected player skips that step.
    TakeStep(crate::TurnStep),
    /// Activating the loyalty abilities of these permanents.
    ActivateLoyaltyAbilities(Objects),
    /// Blocking with these creatures, as "This creature can't block." says.
    /// [Rules](combat_docs#block).
    Block(Objects),
    /// Untapping these permanents, or a [`Group`], during their controller's untap step.
    UntapInUntapStep(Objects),
    /// "Untap this artifact during each other player's untap step.": the permanents untap in
    /// the untap step of each of these players, together with that player's own permanents
    /// ([CR 502.3]): "Then they untap them all simultaneously." It is no choice, and an effect
    /// that keeps a permanent tapped during its controller's untap step says nothing of another
    /// player's. Made with [`When::AsUsual`] for "you", whom `players` is read for. Bender's
    /// Waterskin says it of itself.
    ///
    /// [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
    UntapDuringUntapStepOf { objects: Objects, players: Players },
    /// "You draw a card during each opponent's draw step.": the player draws one card in the draw
    /// step of each of these players, right after that player's own draw and before anyone receives
    /// priority. It is no triggered ability, as the ruling on the emblem of Teferi, Who Slows the
    /// Sunset says, so nothing goes on the stack ([CR 504.1]): "First, the active player draws a
    /// card. This turn-based action doesn't use the stack." Each object that says it makes a draw of
    /// its own. Made with [`When::AsUsual`] for "you", whom the players are read for.
    ///
    /// [CR 504.1]: https://yawgatog.com/resources/magic-rules/#R5041
    DrawDuringDrawStepOf(Players),
    /// Choosing a card in a graveyard as a target, as "Cards in graveyards can't be the targets of
    /// spells or abilities." says ([CR 115.1]): "The targets are object(s) and/or player(s) the
    /// spell or ability will affect." Made with [`When::Never`], and the players are those whose
    /// spells and abilities it stops. What affects a card in a graveyard without targeting it is not
    /// stopped. Dennick, Pious Apprentice.
    ///
    /// [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
    TargetGraveyardCards,
    /// The creature may block any number of attackers. [Rules](combat_docs#blockanynumber).
    BlockAnyNumber(Objects),
    /// Attacking with these creatures, as "This creature can't attack." says.
    /// [Rules](combat_docs#attack).
    Attack(Objects),
    /// Attacking "you" or a planeswalker you control with these creatures, as Eriette of the
    /// Charmed Apple's "Each creature that's enchanted by an Aura you control can't attack you
    /// or planeswalkers you control." says. [Rules](combat_docs#attackyouoryourplaneswalkers).
    AttackYouOrYourPlaneswalkers(Objects),
    /// Attacking their owner with these creatures, as Alexios, Deimos of Kosmos's "can't attack its
    /// owner" says (see CR 508.1c). Their owner's planeswalkers, and battles that player protects,
    /// can still be attacked. Made with [`When::Never`] for "you", of [`Objects::This`].
    AttackItsOwner(Objects),
    /// Activating the activated abilities of the sources these name, as "Activated
    /// abilities of sources with the chosen name can't be activated unless they're mana
    /// abilities." and "Activated abilities of artifacts can't be activated." say
    /// ([CR 602.5]): "A player can't begin to activate an ability that's prohibited from
    /// being activated." With `mana_abilities` false, mana abilities are the exception; with
    /// it true, they are stopped too.
    ///
    /// [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
    ActivateAbilities {
        sources: AbilitySources,
        mana_abilities: bool,
    },
    /// Activating the activated abilities of the permanents these name, mana abilities among
    /// them, as "Its activated abilities can't be activated for as long as it remains tapped."
    /// says ([CR 602.5]): "A player can't begin to activate an ability that's prohibited from
    /// being activated." Only a resolving effect starts it, on each permanent it names, so it
    /// follows those permanents whatever becomes of its source. Made with [`When::Never`] for
    /// [`Players::EachPlayer`]. Braided Net.
    ///
    /// [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
    ActivateAbilitiesOf(Objects),
    /// Countering these spells ([CR 701.6a]): "To counter a spell or ability means to cancel
    /// it, removing it from the stack." With [`When::Never`], "that spell can't be
    /// countered". With [`Objects::This`], the rule applies to counter attempts by any
    /// player. With [`Objects::All`] on the stack, the named players control the protected
    /// spells. A spell or ability may still target a protected spell.
    ///
    /// [CR 701.6a]: https://yawgatog.com/resources/magic-rules/#R7016a
    Counter(Objects),
    /// Countering any spell or ability, as "Spells and abilities can't be countered." says
    /// ([CR 701.6a]): "To counter a spell or ability means to cancel it, removing it from the
    /// stack." Made with [`When::Never`], and the players control the protected spells and
    /// abilities. One with no legal target left still doesn't resolve ([CR 608.2b]), because
    /// the rules remove it and nothing counters it.
    ///
    /// [CR 701.6a]: https://yawgatog.com/resources/magic-rules/#R7016a
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    CounterAny,
    /// Preventing damage. With `When::Never` for each player, "Damage can't be prevented"
    /// (see [CR 615.12]). This also stops protection from preventing damage. Protection's
    /// targeting restrictions still apply (see [CR 702.16b]). With `combat_only`, only combat
    /// damage: Frenzied Baloth's "Combat damage can't be prevented."
    ///
    /// [CR 615.12]: https://yawgatog.com/resources/magic-rules/#R61512
    /// [CR 702.16b]: https://yawgatog.com/resources/magic-rules/#R70216b
    PreventDamage { combat_only: bool },
    /// What casting the spells a filter accepts costs, read of each spell's own
    /// characteristics, as "Noncreature spells cost {1} more to cast." says. It changes the
    /// total cost ([CR 601.2f]): "The total cost is the mana cost or alternative cost (as
    /// determined in rule 601.2b), plus all additional costs and cost increases, and minus
    /// all cost reductions." Made with [`When::AsUsual`]: the spells are cast when they
    /// always may be. A [`Filter::InZone`] in `spells` is the zone the spell is cast from, as
    /// "Spells you cast from your graveyard cost {2} less to cast." says. For whose zone it is, see
    /// [`Filter::for_each_cast_zone`].
    ///
    /// With `nth`, it changes only the cost of the nth of those spells each player casts in a
    /// turn, counting the ones cast before the permanent that says it arrived: "The first
    /// non-Lemur creature spell with flying you cast during each of your turns costs {1} less
    /// to cast." is the first, on a static ability whose condition is that it is your turn. A
    /// spell counts once it becomes cast ([CR 601.2i]), so not while its own cost is determined.
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
    SpellCosts {
        spells: Filter,
        change: SpellCost,
        nth: Option<u8>,
    },
    /// What activating the activated abilities of some sources costs, as "Enchanted
    /// artifact's activated abilities cost {2} less to activate." says
    /// ([`super::AbilityCost`]). Made with [`When::AsUsual`].
    AbilityCosts(super::AbilityCost),
    /// [`Governed::AbilityCosts`] for a reduction by an amount that the game counts, as
    /// "Activated abilities of creatures you control cost {X} less to activate, where X is
    /// Agatha's power." says. `cost` has everything but the number, so its `less` and `more` are
    /// 0. "This" of the amount is the permanent with the static ability, and "you" its
    /// controller. Made with [`RuleChange::ability_costs_less_by`].
    AbilityCostsBy {
        cost: super::AbilityCost,
        less: &'static Amount,
    },
    /// What the players pay to unlock doors, by a fixed change ([`RuleChange::unlock_costs`]).
    UnlockCosts(SpellCost),
    /// Casting the spells a filter accepts from `from`, or from any zone where it is `None`,
    /// for `cost` rather than their mana costs: "You may pay {W}{U}{B}{R}{G} rather than pay the
    /// mana cost for spells you cast." says (Leyline of Mutation), or with `cost` `None`, "You
    /// may cast spells from your hand without paying their mana costs." A cost of {0} is `Some`.
    /// Either is an alternative cost ([CR 118.9]): "An alternative cost is a cost listed in a
    /// spell's text, or applied to it from another effect, that its controller may pay rather than
    /// paying the spell's mana cost." So X is 0 (see CR 107.3b), and it is never paid with another
    /// alternative cost (see CR 118.9a). Additional costs and cost increases are still paid.
    /// [`When::AsUsual`] keeps normal timing, as with Omniscience, and [`When::AsInstant`] allows
    /// the cast as though the spell had flash when this cost is used, as with Aluren.
    ///
    /// With `parts`, the caster also pays counters, as "by paying {E} rather than paying their mana
    /// costs" says (Primal Prayers), and `cost` is `Some`.
    ///
    /// With `nth`, it is offered only for the nth of those spells each player casts in a turn,
    /// counted as [`Governed::SpellCosts`] counts them. With `own_turn`, it is offered to each
    /// player only during that player's own turn. "The first spell each player casts during each
    /// of their turns may be cast without paying its mana cost." (Weftwalking) is both.
    ///
    /// With `once_each_turn`, the permanent that says it offers it for one spell each turn, which
    /// its controller chooses by casting a spell for it, as "Once each turn, you may pay {0}
    /// rather than pay the mana cost for a spell you cast from exile." says (Warped Space). The
    /// permanent remembers the use as it does that of an ability's
    /// [`crate::Limit::OnceEachTurn`], so a second such permanent offers it once more.
    ///
    /// A `cost` of mana has no {X}, is made with [`When::AsUsual`] unless it has `parts`,
    /// and has neither `nth` nor `own_turn`, and only such a cost has `once_each_turn`. A game's
    /// cards may name one such cost of spells cast from any zone, and one of spells cast from a
    /// named zone ([`crate::KeyedGrants::MOST`]).
    ///
    /// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
    AlternativeCost {
        spells: Filter,
        from: Option<crate::ids::Zone>,
        cost: Option<ManaCost>,
        parts: &'static [CostPart],
        nth: Option<u8>,
        own_turn: bool,
        once_each_turn: bool,
    },
    /// The spells a filter accepts have a keyword that names another way to pay for them, with
    /// this cost, as "Each legendary spell you cast that's one or more colors has web-slinging
    /// {G}{W}{U}." says. The players are those who cast the spells. The keyword's cost is an
    /// alternative cost (see [CR 118.9]): "An alternative cost is a cost listed in a spell's
    /// text, or applied to it from another effect, that its controller may pay rather than
    /// paying the spell's mana cost." It is offered beside the spell's mana cost and any cost
    /// of the same keyword that the spell prints. The filter reads the spell as it is proposed,
    /// in whatever zone it is cast from. Made with [`When::AsUsual`]. A game's cards may name at most
    /// [`crate::KeyedGrants::MOST`] different ones.
    ///
    /// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
    KeyedCost {
        spells: Filter,
        keyword: CostKeyword,
        cost: ManaCost,
    },
    /// The cards these players hold that a filter accepts have warp with this cost, as "Artifact
    /// cards and red creature cards in your hand have warp {2}{R}." says ([CR 702.185a]): "You
    /// may cast this card from your hand by paying [cost] rather than its mana cost". It is
    /// offered beside the card's mana cost and any warp it prints, and a spell cast for it has
    /// the same delayed ability as a printed warp gives, whether or not the permanent that says
    /// this is still there. Made with [`When::AsUsual`]. A game's cards may name one such cost
    /// ([`crate::KeyedGrants::MOST`]). Tannuk, Steadfast Second says it.
    ///
    /// [CR 702.185a]: https://yawgatog.com/resources/magic-rules/#R702185a
    GrantWarp { cards: Filter, cost: ManaCost },
    /// "Once during each of your turns, you may cast a [spell] from [zones] without paying its mana
    /// cost." An alternative cost of nothing ([CR 118.9]), so X is 0 (see CR 107.3b) and additional
    /// costs are still paid. The permanent that says it offers it for one spell on each of its
    /// controller's turns, spent as a spell is cast for it. A library means its top card. It gives a
    /// cost and no permission: that card may be cast for it only where another effect lets the
    /// player cast it. Made with [`When::AsUsual`].
    ///
    /// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
    CastFreeOnceEachTurn { spells: Filter, from: ZoneSet },
    /// The spells a filter accepts may be cast by collecting evidence N rather than for their mana
    /// costs, as "You may collect evidence 10 rather than pay the mana cost for spells you cast."
    /// says: an alternative cost ([CR 118.9]): "An alternative cost is a cost listed in a spell's
    /// text, or applied to it from another effect, that its controller may pay rather than paying
    /// the spell's mana cost." So X is 0 (see CR 107.3b), and it is never paid with another
    /// alternative cost (see CR 118.9a). A spell cast so did not have evidence collected by its
    /// own cost ([CR 701.59c]): "A spell that has an ability that allows a player to collect
    /// evidence as an additional cost to cast it may have another ability that refers to whether
    /// evidence was collected. These abilities are linked." Made with [`When::AsUsual`]. A game's
    /// cards may name one amount, and then no cost of spells cast from a named zone
    /// ([`crate::KeyedGrants::MOST`]).
    ///
    /// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
    /// [CR 701.59c]: https://yawgatog.com/resources/magic-rules/#R70159c
    CollectEvidenceInstead { spells: Filter, evidence: u8 },
    /// The spells a filter accepts have a keyword that lets their caster do something else than
    /// pay some of their mana: delve, convoke or improvise, as "Spells you cast have delve." says.
    /// Such a keyword works while the spell is on the stack, once its total cost is determined
    /// ([CR 702.66a], [CR 702.51a], [CR 702.126a]), so the rule is read of the face being cast as
    /// its caster pays. A spell that prints the keyword gains nothing by having it twice
    /// ([CR 702.66c]): "Multiple instances of delve on the same spell are redundant." A spell
    /// with both convoke and improvise pays with convoke alone. The players are those who cast
    /// the spells. Made with [`When::AsUsual`]. Teval, Arbiter of Virtue.
    ///
    /// [CR 702.66a]: https://yawgatog.com/resources/magic-rules/#R70266a
    /// [CR 702.51a]: https://yawgatog.com/resources/magic-rules/#R70251a
    /// [CR 702.126a]: https://yawgatog.com/resources/magic-rules/#R702126a
    /// [CR 702.66c]: https://yawgatog.com/resources/magic-rules/#R70266c
    GrantPayment { spells: Filter, keyword: Keywords },
    /// "For each {B} in a cost, you may pay 2 life rather than pay that mana.": the players may
    /// pay each symbol of this color in any cost they pay as they would a Phyrexian one
    /// ([CR 107.4f]): "A Phyrexian mana symbol represents a cost that can be paid either with one
    /// mana of its color or by paying 2 life." A hybrid symbol with a half of the color is one
    /// they may choose to pay with that color, and generic mana never is, whatever mana pays it.
    /// The cost itself is unchanged, so this applies once it is totaled. Made with
    /// [`When::AsUsual`].
    ///
    /// [CR 107.4f]: https://yawgatog.com/resources/magic-rules/#R1074f
    LifeForMana(ManaColor),
    /// "As an additional cost to cast blue permanent spells, you may pay 2 life. Those spells cost
    /// {U} less to cast if you paid life this way. This effect reduces only the amount of blue mana
    /// you pay.": for each spell a filter accepts, an additional cost ([CR 118.8]) that its caster
    /// may pay once, and a reduction of its total cost by one symbol of the color if they do
    /// ([CR 601.2f]). Two permanents that say it let a player pay twice. It is offered only while
    /// the cost has a symbol of the color, a hybrid one with a half of it included, since it
    /// reduces nothing else. The spell gets no Phyrexian symbol. The filter reads the face being
    /// cast. Made with [`When::AsUsual`] for "you". The Defilers of Dominaria United say it.
    ///
    /// [CR 118.8]: https://yawgatog.com/resources/magic-rules/#R1188
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    LifeForLess { spells: Filter, color: ManaColor },
    /// "Players can't pay life to cast spells or to activate abilities that aren't mana
    /// abilities.": with [`When::Never`], a spell or such an ability whose cost has the players pay
    /// life can't be cast or activated ([CR 118.3]): "A player can't pay a cost without having the
    /// necessary resources to pay it fully." An optional payment of life, such as for a Phyrexian
    /// symbol, isn't offered. A cost of 0 life can still be paid (see CR 119.4b), and so can life
    /// for a mana ability, for a special action or as something resolves. Karn's Sylex says it.
    ///
    /// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
    PayLifeToCastOrActivate,
    /// "Mana abilities of this land cost an additional 1 life to activate.": each activated mana
    /// ability of these permanents takes this much more life, those of their basic land types
    /// ([CR 305.6]) and those an effect grants them among them. It is a cost increase ([CR 601.2f]),
    /// paid with the ability's other costs. Made with [`When::AsUsual`] for "you", of the permanent
    /// with the ability ([`Objects::This`]). Thran Portal says it.
    ///
    /// [CR 305.6]: https://yawgatog.com/resources/magic-rules/#R3056
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    ManaAbilitiesCostLife { of: Objects, life: u8 },
    /// The spells a filter accepts have emerge, with an emerge cost equal to their mana cost, as
    /// "Each creature spell you cast has emerge. The emerge cost is equal to its mana cost." says
    /// ([CR 702.119a]): "You may cast this spell by paying [cost] and sacrificing a creature
    /// rather than paying its mana cost". The filter reads the face being cast. A face with no
    /// mana cost, a face-down spell included, gets none, and an emerge the face prints stays
    /// beside it. The players are those who cast the spells. Made with [`When::AsUsual`].
    /// Herigast, Erupting Nullkite.
    ///
    /// [CR 702.119a]: https://yawgatog.com/resources/magic-rules/#R702119a
    GrantEmerge { spells: Filter },
    /// The players themselves: what [`PlayerRules`] names, as "your life total can't change and
    /// you gain protection from everything" says. Made with [`When::AsUsual`]: the change is to
    /// the players, not to when they do something.
    Player(PlayerRules),
    /// A numerical hand limit or adjustment, as on Recycle or Thought Devourer.
    /// Use with [`When::AsUsual`]. Each copy applies separately.
    /// See [CR 613.11](https://yawgatog.com/resources/magic-rules/#R61311):
    /// "All other such effects are applied in timestamp order."
    MaximumHandSize(HandSize),
    /// Spending mana as though it were mana of any color to activate abilities of the
    /// permanents a filter accepts, as "You may spend mana as though it were mana of any color
    /// to activate abilities of creatures you control." says. Made with [`When::AsUsual`]:
    /// colored and hybrid symbols in those activation costs may be paid with mana of any type,
    /// while `{C}` symbols still require colorless mana (see CR 107.4c).
    SpendAsAnyColor(Filter),
    /// "Mana of any type can be spent to activate [objects'] abilities.": as
    /// [`Governed::SpendAsAnyColor`], for `{C}` symbols too (see CR 609.4b). Of the permanent
    /// with the ability ([`Objects::This`]). Sharkey, Tyrant of the Shire.
    SpendAnyTypeToActivate(Objects),
    /// When equip abilities can be activated, or what the first one costs ([`EquipRule`]).
    Equip(EquipRule),
    /// "You can spend mana of any type to cast creature spells.": each symbol of what a spell the
    /// filter accepts costs, `{C}` too, may be paid with mana of any type, from whatever zone and
    /// for whatever cost it is cast ([CR 609.4b]): "this affects only how the player may pay a
    /// cost. It doesn't change that cost, and it doesn't change what mana was actually spent to
    /// pay that cost. The same is true for effects that say “mana of any type can be spent.”"
    /// Made with [`When::AsUsual`] for "you". Vizier of the Menagerie.
    ///
    /// [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
    SpendAnyTypeToCast(Filter),
    /// "You may spend mana as though it were mana of any color to cast Case spells.": each colored
    /// and hybrid symbol of what a spell the filter accepts costs may be paid with mana of any
    /// type, while `{C}` symbols still require colorless mana (see CR 107.4c). It is
    /// [`Governed::SpendAnyTypeToCast`] otherwise: whatever zone and cost the spell is cast from
    /// and for. Made with [`When::AsUsual`] for "you". Case File Auditor.
    SpendAsAnyColorToCast(Filter),
    /// "All creatures able to block [objects] do so.": each creature able to block one of
    /// these attackers has, for each of them, a requirement to block it.
    /// [Rules](combat_docs#mustblock).
    MustBlock(Objects),
    /// "[Objects] must be blocked if able": one requirement for each of these attackers,
    /// obeyed when one or more creatures block it. [Rules](combat_docs#mustbeblocked).
    MustBeBlocked(Objects),
    /// These attackers can be blocked only as `by` allows: by the creatures a filter accepts
    /// or refuses, by enough or few enough creatures, or by no creature with greater power.
    /// [Rules](combat_docs#blockedby).
    BlockedBy { attackers: Objects, by: BlockedBy },
    /// These blockers can block only attackers accepted by the filter.
    /// [Rules](combat_docs#blocksonly).
    BlocksOnly {
        blockers: Objects,
        attackers: &'static Filter,
    },
    /// The creatures `Objects` names can attack as though they didn't have defender.
    /// [Rules](combat_docs#attackdespitedefender).
    AttackDespiteDefender(Objects),
    /// "[Objects] attacks each combat if able": a requirement of each of these creatures.
    /// [Rules](combat_docs#mustattack).
    MustAttack(Objects),
    /// "[Objects] blocks this turn if able": a requirement that each of these creatures blocks,
    /// whatever attacker it blocks. [Rules](combat_docs#blocksanyifable).
    BlocksAnyIfAble(Objects),
    /// The creature an effect goaded. [Rules](combat_docs#goaded).
    Goaded,
    /// "[Creatures] can't attack or block alone": a restriction on each of these creatures
    /// as an attacker if `attack`, and as a blocker if `block`. [Rules](combat_docs#alone).
    Alone {
        attack: bool,
        block: bool,
        creatures: Objects,
    },
    /// "No more than [n] creatures can attack each combat", and the same of blocking: a
    /// restriction on the declaration as a whole. [Rules](combat_docs#combatlimit).
    CombatLimit {
        attackers: Option<u8>,
        blockers: Option<u8>,
    },
    /// "Creatures can't attack you unless their controller pays [cost] for each creature they
    /// control that's attacking you": a cost to attack the players it applies to.
    /// [Rules](combat_docs#attackcost).
    AttackCost(ManaCost),
    /// "Creatures can't attack you or planeswalkers you control unless their controller pays
    /// [cost] for each of those creatures". [Rules](combat_docs#attackcostwithplaneswalkers).
    AttackCostWithPlaneswalkers(ManaCost),
    /// "Creatures can't block unless their controller pays [cost] for each of those creatures": a
    /// cost to block. [Rules](combat_docs#blockcost).
    BlockCost(ManaCost),
    /// "You may play [n] additional lands on each of your turns": more land plays each turn
    /// for the players it applies to ([CR 305.2]): "A player can normally play one land during
    /// their turn; however, continuous effects may increase this number." Each permanent that
    /// makes one adds its `n`, so two that each add one let a player play three lands. Made
    /// with [`When::AsUsual`] for "you", as Exploration, Azusa, Lost but Seeking and Oracle of
    /// Mul Daya say it.
    ///
    /// [CR 305.2]: https://yawgatog.com/resources/magic-rules/#R3052
    ExtraLandPlays(u8),
    /// "You may play lands from your graveyard": lets the players it applies to play land
    /// cards from the named zone using their normal land plays and timing ([CR 116.2a]): "To
    /// play a land, a player puts that land onto the battlefield from the zone it was in
    /// (usually that player's hand)." Made with [`When::AsUsual`] for [`Zone::Graveyard`], as
    /// Crucible of Worlds, Ramunap Excavator, and Icetill Explorer say it, or for
    /// [`Zone::Library`], which means the top card of the library: "You may play lands from
    /// the top of your library", as Augur of Autumn and Courser of Kruphix say it.
    ///
    /// [CR 116.2a]: https://yawgatog.com/resources/magic-rules/#R1162a
    PlayLandsFrom(Zone),
    /// [`Governed::PlayLandsFrom`] for the lands that a filter accepts, as Crystal Skull, Isu
    /// Spyglass's "you may play historic lands ... from the top of your library".
    PlayMatchingLandsFrom { zone: Zone, lands: Filter },
    /// "If you would pay life while your library has at least that many cards in it, exile that
    /// many cards from the top of your library instead." (Ashiok, Wicked Manipulator). No life is
    /// lost, and a player still can't pay more than they have (see CR 119.4).
    PayLifeFromLibrary,
    /// Matching spells can't be cast from these zones (see CR 601.3).
    CastFromZone { zones: ZoneSet, spells: Filter },
    /// No card in these zones can be played, as a land or a spell (Memory Vessel, CR 701.18b).
    PlayFromZone { zones: ZoneSet },
    /// Matching cards in these zones can't enter the battlefield (see CR 101.2).
    EnterFromZone { objects: Filter, from: ZoneSet },
    /// "[Objects] attacks [player] this turn if able": a requirement of each of these creatures.
    /// [Rules](combat_docs#attacksplayerifable).
    AttacksPlayerIfAble(Objects),
    /// "Each creature attacks each combat if able and attacks a player other than you if
    /// able": two requirements of each creature a filter accepts, whoever controls it.
    /// [Rules](combat_docs#attacksothersifable).
    AttacksOthersIfAble(Objects),
    /// "You may cast [filter] spells from the top of your library": the top card of the
    /// library of each player it applies to may be cast if the filter accepts it, with its
    /// normal timing and costs (see CR 601.3). The filter reads the spell's own
    /// characteristics. Made with [`When::AsUsual`], as Augur of Autumn and Vizier of the
    /// Menagerie (creature spells) and Mystic Forge (artifact and colorless nonland spells)
    /// say it.
    ///
    /// With `pay_life`, "If you cast a spell this way, pay life equal to its mana value rather
    /// than pay its mana cost.": an alternative cost ([CR 118.9]), which the permission asks
    /// for, so the spell is cast from there for no other. X is 0 (see CR 107.3b). The cast is
    /// offered only to a player with that much life ([CR 119.4]): "If a cost or effect allows
    /// a player to pay an amount of life greater than 0, the player may do so only if their
    /// life total is greater than or equal to the amount of the payment." Gwenom, Remorseless
    /// says it.
    ///
    /// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
    /// [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194
    CastFromLibraryTop { spells: Filter, pay_life: bool },
    /// "Once each turn, you may cast [a filter spell] from the top of your library": as
    /// [`Governed::CastFromLibraryTop`], for the card's own costs, but each permanent that says it
    /// lets its controller cast one such spell each turn, whoever's turn it is. Two of them give
    /// two casts, and one that left and returned is a new object whose permission is unused.
    /// Besides what the spell is, the filter may compare its power with a number, which is read
    /// of the card in the library, a characteristic-defining ability included ([CR 604.3]):
    /// "Characteristic-defining abilities function in all zones." Only a static ability says it.
    /// Assemble the Players (creature spells with power 2 or less).
    ///
    /// [CR 604.3]: https://yawgatog.com/resources/magic-rules/#R6043
    CastFromLibraryTopOnceEachTurn { spells: Filter },
    /// "You may cast [filter] spells from the top of your library by [paying `parts`] in addition to
    /// paying their other costs": as [`Governed::CastFromLibraryTop`], for the card's own costs and
    /// an additional one ([CR 118.8]): "Some spells and abilities have additional costs." The cost
    /// joins the spell's total cost ([CR 601.2f]), so it combines with the spell's own additional and
    /// alternative costs, and the spell is offered only while it can be paid. Another permission that
    /// asks for nothing more is a way of its own to cast the card. Nothing in the filter may turn on
    /// the value of X. Falco Spara, Pactweaver.
    ///
    /// [CR 118.8]: https://yawgatog.com/resources/magic-rules/#R1188
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    CastFromLibraryTopWithParts {
        spells: Filter,
        parts: &'static [CostPart],
    },
    /// "The top card of your library has plot. The plot cost is equal to its mana cost. You may
    /// plot nonland cards from the top of your library." (see CR 702.170f). The card's own plot
    /// ability works there too. Made with [`When::AsUsual`] for "you": Fblthp, Lost on the Range.
    PlotFromLibraryTop,
    /// "You may cast [filter] spells from your graveyard": each player it applies to may cast the
    /// cards in their graveyard whose face the filter accepts, with their normal timing and
    /// costs, as often as they can pay ([CR 601.3]): "A player can begin to cast a spell only if
    /// a rule or effect allows that player to cast it and no rule or effect prohibits that player
    /// from casting it." Made with [`When::AsUsual`]. Hades, Sorcerer of Eld says it of every
    /// spell during your turn.
    ///
    /// With `parts`, "by paying [parts] in addition to paying their other costs", an additional
    /// cost ([CR 118.8]): "Some spells and abilities have additional costs." They are life or
    /// forage, and a game's cards may name one that is paid with objects
    /// ([`crate::AddedGrant`]). Life is checked ([CR 119.4]): "If a cost or effect allows a player to pay an amount of life greater than
    /// 0, the player may do so only if their life total is greater than or equal to the amount of
    /// the payment." With `enters_with`, "If you cast a spell this way, that [permanent] enters
    /// with a [kind] counter on it." Noctis, Prince of Lucis has both, and Osteomancer Adept says it until end of turn. A player who may cast the
    /// card from there in another way as well does so rather than pay `parts`.
    ///
    /// [CR 118.8]: https://yawgatog.com/resources/magic-rules/#R1188
    /// [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194
    /// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
    CastFromGraveyard {
        spells: Filter,
        parts: &'static [CostPart],
        enters_with: Option<CounterKind>,
    },
    /// "You may cast [a filter spell] from your graveyard this turn.": as
    /// [`Governed::CastFromGraveyard`], for the card's own costs and at its normal timing, but
    /// for one spell ([CR 601.3]): "A player can begin to cast a spell only if a rule or effect
    /// allows that player to cast it". Only a resolving effect starts it, and each time it does
    /// allows one cast, which uses it up as the spell becomes cast, whether or not the spell
    /// resolves. A player who may cast the card from there in another way that costs no more does
    /// that instead, and keeps this permission.
    ///
    /// With `enters_with`, "it enters with a [kind] counter on it", and with `changed`, "and is a
    /// [subtype] in addition to its other types": what these say of the spell cast this way, and
    /// of the permanent it becomes ([CR 400.7a]): "Effects from spells, activated abilities, and
    /// triggered abilities that change the characteristics or controller of a permanent spell on
    /// the stack continue to apply to the permanent that spell becomes." They only add card types
    /// and subtypes. A copy of the spell has neither. Made with [`When::AsUsual`]. The Tomb of
    /// Aclazotz.
    ///
    /// [CR 400.7a]: https://yawgatog.com/resources/magic-rules/#R4007a
    /// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
    CastOnceFromGraveyard {
        spells: Filter,
        enters_with: Option<CounterKind>,
        changed: &'static [super::Modification],
    },
    /// "You may cast [filter spells] from any graveyard": as [`Governed::CastFromGraveyard`],
    /// for the card's own costs and at its normal timing, from any player's graveyard ([CR 601.3]).
    /// With `exiled_instead`, a spell cast this way is exiled instead of going to a graveyard.
    /// Made with [`When::AsUsual`]. The Great Work (Urabrask).
    CastFromAnyGraveyard {
        spells: Filter,
        exiled_instead: bool,
    },
    /// Blocking these attacking creatures, as "This creature can't be blocked." and Kappa
    /// Cannoneer's "It can't be blocked this turn." say. [Rules](combat_docs#beblocked).
    BeBlocked(Objects),
    /// "[Blockers] block [attackers] this combat if able": for each pair of a blocker and an
    /// attacker these name, a requirement that the blocker block that attacker.
    /// [Rules](combat_docs#blocksifable).
    BlocksIfAble {
        blockers: Objects,
        attackers: Objects,
    },
    /// These creatures assign combat damage as `by` says rather than equal to their power
    /// ([CR 510.1a]): "Each attacking creature and each blocking creature assigns combat
    /// damage equal to its power." Made with [`When::AsUsual`], for "you". Doran, the Siege
    /// Tower says it of each creature (`Objects::All` on the battlefield, read from the
    /// permanents that say it), Rhox of itself, and Ophidian's trigger of itself for the turn.
    ///
    /// [CR 510.1a]: https://yawgatog.com/resources/magic-rules/#R5101a
    AssignsCombatDamage { creatures: Objects, by: Assigns },
    /// These creatures station permanents using their toughness rather than their power, as
    /// [`Assigns::Toughness`] says ([CR 702.184c]): "Static abilities may modify the result of a
    /// station ability by causing it to use a characteristic other than the tapped creature's
    /// power to determine the number of counters placed on the permanent with the station
    /// ability." Read for the creature a station cost tapped
    /// as the ability resolves, from last known information if it has left. It does not change
    /// which creatures may be tapped. Made with [`When::AsUsual`], for "you", of the creatures a
    /// filter accepts. Tapestry Warden.
    ///
    /// [CR 702.184c]: https://yawgatog.com/resources/magic-rules/#R702184c
    StationsWith { creatures: Objects, by: Assigns },
    /// These creatures saddle Mounts and crew Vehicles with an amount other than their power, as
    /// [`CrewPower`] says: "This creature saddles Mounts and crews Vehicles as though its power
    /// were 2 greater." The other rules keep reading the creature's real power ([CR 609.4]):
    /// "Some effects state that a player may do something 'as though' some condition were true or
    /// a creature can do something 'as though' some condition were true. This applies only to the
    /// stated effect." It counts toward the total that a crew or a saddle cost asks for
    /// ([CR 702.122a], [CR 702.171a]) and doesn't change which creatures may be tapped. Made with
    /// [`When::AsUsual`], for "you", of the creature with the ability ([`Objects::This`]).
    ///
    /// [CR 609.4]: https://yawgatog.com/resources/magic-rules/#R6094
    /// [CR 702.122a]: https://yawgatog.com/resources/magic-rules/#R702122a
    /// [CR 702.171a]: https://yawgatog.com/resources/magic-rules/#R702171a
    CrewsWith { creatures: Objects, by: CrewPower },
    /// Attacking and blocking with these creatures, as Pacifism's "Enchanted creature can't
    /// attack or block." and Blind-Spot Giant's "This creature can't attack or block unless you
    /// control another Giant." say. [Rules](combat_docs#attackorblock).
    AttackOrBlock(Objects),
    /// The "legend rule" ([CR 704.5j]): "If two or more legendary permanents with the same name
    /// are controlled by the same player, that player chooses one of them, and the rest are put
    /// into their owners' graveyards. This is called the 'legend rule.'" With [`When::Never`] it
    /// doesn't apply to the permanents the expression names, which are neither put away nor
    /// counted among the others with their name. Spider-Verse says it of Spiders you control,
    /// Mirror Gallery of every permanent.
    ///
    /// [CR 704.5j]: https://yawgatog.com/resources/magic-rules/#R7045j
    LegendRule(Objects),
    /// Removing the damage marked on this permanent as the cleanup step does ([CR 514.2]): "all
    /// damage marked on permanents (including phased-out permanents) is removed". With
    /// [`When::Never`], "Damage isn't removed from this creature during cleanup steps." It is
    /// still removed as the creature regenerates (see CR 120.6). Ancient Adamantoise.
    ///
    /// [CR 514.2]: https://yawgatog.com/resources/magic-rules/#R5142
    RemoveDamageInCleanup(Objects),
    /// Sacrificing this permanent ([CR 701.21a]): "To sacrifice a permanent, its controller moves
    /// it from the battlefield directly to its owner's graveyard." With [`When::Never`], "This
    /// token can't be sacrificed.": no effect sacrifices it or offers it for a sacrifice, and no
    /// cost that sacrifices it can be paid ([CR 101.2]): "When a rule or effect allows or directs
    /// something to happen, and another effect states that it can't happen, the "can't" effect
    /// takes precedence." Zurgo, Thunder's Decree gives it to tokens.
    ///
    /// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
    /// [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a
    BeSacrificed(Objects),
    /// Becoming suspected ([CR 701.60a]): "Certain spells and abilities instruct a player to suspect
    /// a creature." With [`When::Never`], "Enchanted creature ... can't become suspected.": an
    /// instruction to suspect it does nothing to it ([CR 101.2]). A creature that is suspected
    /// already stays so (see CR 614.17a). Airtight Alibi.
    ///
    /// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
    /// [CR 701.60a]: https://yawgatog.com/resources/magic-rules/#R70160a
    BecomeSuspected(Objects),
    /// Crewing Vehicles with these creatures ([CR 702.122a]). With [`When::Never`], "Enchanted
    /// permanent can't ... crew Vehicles.": the creature can't be tapped to pay the cost of a crew
    /// ability ([CR 101.2]). It may still saddle a Mount and pay any other cost that taps it.
    /// Intercessor's Arrest.
    ///
    /// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
    /// [CR 702.122a]: https://yawgatog.com/resources/magic-rules/#R702122a
    Crew(Objects),
    /// Turning these permanents face up, by the special action ([CR 116.2b]) or by an effect
    /// ([`crate::Effect::TurnFaceUp`]). With [`When::Never`], "As long as enchanted creature is
    /// face down, it can't be turned face up.", as Unable to Scream says of what it enchants
    /// ([CR 101.2]). A permanent that is face up can't be turned face up anyway, so the change
    /// needs no condition. Of
    /// [`Objects::All`], "Permanents your opponents control can't be turned face up", which Karlov
    /// Watchdog says during your turn.
    ///
    /// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
    /// [CR 116.2b]: https://yawgatog.com/resources/magic-rules/#R1162b
    TurnFaceUp(Objects),
    /// "The Aetherspark can't be attacked": creatures can't be declared attacking the
    /// planeswalker. [Rules](combat_docs#beattacked).
    BeAttacked(Objects),
    /// "They can't attack you or planeswalkers you control this turn.": no creature can be declared
    /// attacking the player this applies to or a planeswalker they control.
    /// [Rules](combat_docs#beattackedwithplaneswalkers).
    BeAttackedWithPlaneswalkers,
    /// "If a triggered ability of an Ally you control triggers, that ability triggers an
    /// additional time.", which [`TriggerSources`] describes. Made with [`When::AsUsual`].
    TriggersAgain {
        sources: TriggerSources,
        cause: TriggerCause,
        spells: bool,
        another: bool,
    },
    /// "Artifacts and creatures entering don't cause abilities to trigger.": no triggered ability
    /// triggers because a permanent this filter accepts entered the battlefield, whoever controls
    /// either. The filter is read of the permanent as it is on the battlefield, and the permanent
    /// that says this counts among "all permanents on the battlefield (including the newcomers)"
    /// ([CR 603.6a]), so it silences its own entry and what enters with it. Entering with
    /// counters, entering tapped and "as this enters" are static abilities ([CR 603.6d]) and still
    /// apply. An ability that triggers on something else, such as a land being played, is left
    /// alone. Made with [`When::AsUsual`] for "you", the controller the filter is read for.
    /// Doorkeeper Thrull and Torpor Orb.
    ///
    /// [CR 603.6a]: https://yawgatog.com/resources/magic-rules/#R6036a
    /// [CR 603.6d]: https://yawgatog.com/resources/magic-rules/#R6036d
    EnteringCausesNoTriggers(Filter),
    /// "Permanents entering don't cause abilities of permanents your opponents control to
    /// trigger.": [`Governed::EnteringCausesNoTriggers`] for the abilities of the permanents that
    /// `sources` accepts alone, read for "you" of the permanent with the ability. Elesh Norn.
    EnteringCausesNoTriggersOf { entering: Filter, sources: Filter },
    /// What [`PermanentRule`] says of these permanents, for "you", with [`When::AsUsual`].
    OfPermanents {
        permanents: Objects,
        rule: PermanentRule,
    },
    /// Getting counters of this kind (see CR 122.1). With [`When::Never`], "you can't get
    /// additional poison counters this turn", which a resolving effect or a replacement starts.
    GetCounters(CounterKind),
    /// "You may cast cards exiled with this creature": a permission to cast each card its linked
    /// abilities exiled ([CR 607.2a]), for as long as the card stays in exile, this permanent
    /// stays on the battlefield and the static ability's condition holds. Its terms are on
    /// [`ExiledCasts`]. Made with [`When::AsUsual`] for "you". Azula, Cunning Usurper and
    /// Valgavoth, Terror Eater.
    ///
    /// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
    CastExiledWithThis {
        flash: bool,
        any_mana: bool,
        lands: bool,
        pay_life: bool,
    },
    /// "You may cast [spells] from among cards you own exiled with this creature": as
    /// [`Governed::CastExiledWithThis`], for the cards its controller owns and the faces that
    /// `spells` accepts, with the counters each permanent cast this way enters with
    /// ([`ExiledCasts::enters_with`]). Intrepid Paleontologist.
    CastOwnedExiledWithThis {
        spells: Filter,
        enters_with: Option<(CounterKind, u8)>,
    },
    /// "You may play cards you don't own with stash counters on them from exile": a permission to
    /// play each exiled card that the filter accepts, whoever exiled it, for as long as this
    /// permanent stays on the battlefield and the static ability's condition holds ([CR 601.3]):
    /// "A player can begin to cast a spell only if a rule or effect allows that player to cast it
    /// and no rule or effect prohibits that player from casting it." To play a card is to play it
    /// as a land or cast it ([CR 701.18a]). The filter is read for the permanent's controller.
    /// With `any_mana`, "mana of any type can be spent to cast those spells". Made with
    /// [`When::AsUsual`] for "you", as Tinybones, Bauble Burglar says it during your turn.
    ///
    /// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
    /// [CR 701.18a]: https://yawgatog.com/resources/magic-rules/#R70118a
    PlayFromExile { cards: Filter, any_mana: bool },
    /// "You may cast spells from among cards in exile your opponents own with ice counters on
    /// them": as [`Governed::PlayFromExile`], for spells alone, so no land card is played under it.
    /// With `snow_as_any_color`, "you may spend mana from snow sources as though it were mana of any
    /// color to cast those spells" ([CR 609.4b]): snow mana of any type pays each colored and
    /// hybrid symbol, `{C}` still asks for colorless mana, and other mana pays what its own type
    /// does. A spell cast under another permission gains nothing. Draugr Necromancer.
    ///
    /// [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
    CastFromExile {
        cards: Filter,
        snow_as_any_color: bool,
    },
    /// "Once each turn, you may play a card from exile with a collection counter on it if it was
    /// exiled by an ability you controlled": as [`Governed::PlayFromExile`], for the cards the filter
    /// accepts that an ability exiled while the permanent's controller controlled it
    /// ([CR 109.5]: "The words “you” and “your” on an object refer to the object’s controller"),
    /// whichever object the ability was of. Each permanent that says it lets its controller play one
    /// such card each turn, a land or a spell, whoever's turn it is, as
    /// [`Governed::CastFromLibraryTopOnceEachTurn`] does. With `any_color`, "you may spend mana as
    /// though it were mana of any color to cast it" ([CR 609.4b]), which pays no `{C}`. Only a static
    /// ability says it. Evelyn, the Covetous.
    ///
    /// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
    /// [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
    PlayFromExileOnceEachTurn { cards: Filter, any_color: bool },
    /// Umbra armor ([CR 702.89a]): "“Umbra armor” means “If enchanted permanent would be
    /// destroyed, instead remove all damage marked on it and destroy this Aura.”" It is asked
    /// of each Aura attached to a permanent about to be destroyed, with the ability's
    /// condition, so Dog Umbra has it only while its controller controls the enchanted
    /// creature. Made with [`When::AsUsual`] for "you", of the Aura with the ability
    /// ([`Objects::This`]). Build it with [`crate::Ability::umbra_armor`].
    ///
    /// [CR 702.89a]: https://yawgatog.com/resources/magic-rules/#R70289a
    UmbraArmor(Objects),
    /// "Players can't untap more than one nonbasic land during their untap steps.": each player
    /// it applies to untaps at most `limit` of the permanents a filter accepts in their untap
    /// step ([CR 502.3]): "effects can keep one or more of a player’s permanents from
    /// untapping." The player chooses which, and the others stay tapped. It says nothing of a
    /// permanent that untaps in another player's untap step or by an effect, and each
    /// permanent that says it applies on its own, so two of one card still allow `limit`. Made
    /// with [`When::Never`]. Winter Moon and Damping Field say it.
    ///
    /// [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
    UntapAtMost { permanents: Filter, limit: u8 },
    /// Hexproof ([CR 702.11b]) on the permanents the expression names, as it stops the spells and
    /// abilities the maker's controller controls. With [`When::AsUsual`], for "you", "Creatures
    /// your opponents control can be the targets of spells and abilities as though they didn't
    /// have hexproof.", as Nowhere to Run says. It covers each "hexproof from [quality]", which
    /// "is a hexproof ability" ([CR 702.11d]), and does nothing about shroud or protection. The
    /// permanents keep the keyword, and it still stops any other player.
    ///
    /// [CR 702.11b]: https://yawgatog.com/resources/magic-rules/#R70211b
    /// [CR 702.11d]: https://yawgatog.com/resources/magic-rules/#R70211d
    IgnoreHexproof(Objects),
    /// The triggering of the ward abilities ([CR 702.21a]) of the permanents the expression names:
    /// "Ward is a triggered ability." With [`When::Never`], for "you", "Ward abilities of those
    /// creatures don't trigger.", whoever controls the spell or ability that targets one. Nowhere
    /// to Run says it.
    ///
    /// [CR 702.21a]: https://yawgatog.com/resources/magic-rules/#R70221a
    TriggerWard(Objects),
    /// "X can't be greater than [amount]", said by a spell of the X in its own cost. The value
    /// of X is announced as the spell is cast ([CR 601.2b]), and the amount is read then, so no
    /// later change matters. It is read off the face being cast, never a rule in force: made with
    /// [`RuleChange::spell_x_at_most`] on a static ability that works on the stack.
    ///
    /// [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b
    SpellXAtMost(&'static Amount),
    /// "You can't choose [a permanent the filter accepts] as this spell's target as you cast it."
    /// It limits only what the spell may target as it is cast ([CR 601.2c]), so a target that comes
    /// to match later stays legal, and so does one that an effect gives the spell. It is read off
    /// the face being cast, never a rule in force: made with
    /// [`RuleChange::cant_target_when_casting`] on a static ability that works on the stack.
    /// Enthralling Hold.
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    CantTargetWhenCasting(Filter),
    /// Phasing in, of these permanents. With [`When::Never`], for "you", "It can't phase in for as
    /// long as you control The Phasing of Zhalfir.": one that phased out stays phased out through
    /// its controller's untap step ([CR 502.1]): "all phased-out permanents that the active player
    /// controlled when they phased out phase in." Only a resolving effect starts it, on each
    /// permanent it targeted or acted on, before or after it phases that permanent out. What is
    /// attached to such a permanent waits with it.
    ///
    /// [CR 502.1]: https://yawgatog.com/resources/magic-rules/#R5021
    CantPhaseIn(Objects),
    /// "You have protection from [quality]" ([CR 702.16a]), of these players, for a quality that
    /// [`PlayerRules`] has no bit for. They can't be targeted by spells with the quality or by
    /// abilities from sources with it, can't be enchanted by Auras with it, and damage from sources
    /// with it is prevented. A static ability alone says it, and reads "the chosen card type" off
    /// its own permanent. Serra's Emissary says it.
    ///
    /// [CR 702.16a]: https://yawgatog.com/resources/magic-rules/#R70216a
    PlayerProtection(super::Protection),
    /// "Planeswalkers' loyalty abilities you activate cost an additional [+N] to activate."
    /// ([CR 606.4]): "This cost may be modified by other effects." The number joins the loyalty
    /// symbol's into one cost ([CR 606.5]), so with 1, [−3] becomes [−2] and [0] becomes [+1].
    /// Made with [`crate::When::AsUsual`]. Carth the Lion says it.
    ///
    /// [CR 606.4]: https://yawgatog.com/resources/magic-rules/#R6064
    /// [CR 606.5]: https://yawgatog.com/resources/magic-rules/#R6065
    LoyaltyCosts(i8),
}
