//! Changes to the rules of the game rather than to objects' characteristics ([`RuleChange`]).

use crate::CounterKind;
use crate::ZoneSet;
use crate::characteristics::Keywords;
use crate::cost::{CostKeyword, CostPart};
use crate::effect::{Amount, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::mana::{ManaColor, ManaCost};

use super::PlayerRules;

mod ability_sources;
mod about;
mod another_cost;
mod assigns;
mod blocked_by;
mod cause;
mod crew_power;
mod hand_size;
mod named;
mod shared;
mod spell_cost;
mod when;
mod words;
pub use ability_sources::AbilitySources;
pub use another_cost::GraveyardCasts;
pub use assigns::Assigns;
pub use blocked_by::BlockedBy;
pub use cause::{TriggerCause, TriggerSources};
pub use crew_power::CrewPower;
pub use hand_size::HandSize;
pub use named::Named;
pub(crate) use shared::next_spell_has_rule;
pub use shared::{CANT_BE_COUNTERED, GOADED, NEXT_SPELL_HAS};
pub use spell_cost::{AFFINITY_FOR_ARTIFACTS, SpellCost};
pub use when::When;
pub use words::payment_keyword;

/// A change to a rule of the game rather than to an object's characteristics
/// ([CR 613.11](https://yawgatog.com/resources/magic-rules/#R61311)): "Some continuous
/// effects affect game rules rather than objects." A static ability makes one all the time
/// ([CR 604.1](https://yawgatog.com/resources/magic-rules/#R6041): "Static abilities do
/// something all the time rather than being activated or triggered."), a resolved spell or
/// ability for as long as it says.
///
/// It says who may or may not do what, and when: "Each opponent can cast spells only any
/// time they could cast a sorcery." is each opponent, casting spells, only as a sorcery. A
/// static ability's "as long as" is its [`condition`](crate::Ability::condition), and how
/// long a resolved one lasts is its effect's duration.
#[derive(Clone, Copy, Debug)]
pub struct RuleChange {
    /// Who it applies to, read for the controller of the ability that makes it: of a static
    /// ability, whoever that is now, and of a resolving one, as it resolves.
    pub players: Players,
    /// What they do that it governs.
    pub what: Governed,
    /// When they may do it, or may only.
    pub when: When,
}

/// What a [`RuleChange`] governs the timing of.
#[derive(Clone, Copy, Debug)]
pub enum Governed {
    /// Casting the spells a filter accepts, read of each spell's own characteristics.
    CastSpells(Filter),
    /// Each affected player may cast at most `limit` matching spells per turn.
    SpellCap { spells: Filter, limit: u8 },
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
    /// Blocking with these creatures, as "This creature can't block." says
    /// ([CR 509.1a]): "The defending player chooses which creatures they control, if any,
    /// will block." The players are those who would declare the block: "you", the
    /// creatures' controller.
    ///
    /// [CR 509.1a]: https://yawgatog.com/resources/magic-rules/#R5091a
    Block(Objects),
    /// Untapping these permanents during their controller's untap step.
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
    /// The creature may block any number of attackers. This changes the limit of one in
    /// [CR 509.1a], which says "For each of the chosen creatures, the defending player chooses one
    /// creature for it to block". Use with [`When::AsUsual`] and read it during declaration.
    ///
    /// [CR 509.1a]: https://yawgatog.com/resources/magic-rules/#R5091a
    BlockAnyNumber(Objects),
    /// Attacking with these creatures, as "This creature can't attack." says, or with
    /// `unless_defender_controls`, "This creature can't attack unless defending player
    /// controls an Island." ([CR 508.1c]): "The active player checks each creature they
    /// control to see whether it's affected by any restrictions (effects that say a creature
    /// can't attack, or that it can't attack unless some condition is met)." The filter is
    /// the permanents the defending player must control one of, read for each player the
    /// creature could attack, through the words of the text of the permanent with the
    /// ability: when a text change makes Dandân's "Island" read as "Swamp", it asks for a
    /// Swamp. The players are those who would declare the attack: "you", the creatures'
    /// controller.
    ///
    /// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
    Attack {
        attackers: Objects,
        unless_defender_controls: Option<Filter>,
    },
    /// Attacking "you" or a planeswalker you control with these creatures, as Eriette of the
    /// Charmed Apple's "Each creature that's enchanted by an Aura you control can't attack you
    /// or planeswalkers you control." says. It is a restriction ([CR 508.1c]) on what each
    /// creature attacks, so the creature may still attack another player, a planeswalker of
    /// theirs, or a battle, whoever protects it. "You" is the controller of the permanent with
    /// the ability, and the filter is read for them. A creature put onto the battlefield
    /// attacking may attack them all the same ([CR 508.4c]): "A creature that's put onto the
    /// battlefield attacking or that is stated to be attacking isn't affected by requirements or
    /// restrictions that apply to the declaration of attackers." Made with [`When::Never`], of
    /// the creatures a filter accepts on the battlefield.
    ///
    /// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
    /// [CR 508.4c]: https://yawgatog.com/resources/magic-rules/#R5084c
    AttackYouOrYourPlaneswalkers(Objects),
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
    /// "Spells you cast from your graveyard cost {2} less to cast." says.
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
    /// while `{C}` symbols still require colorless mana (see [CR 107.4c]).
    ///
    /// [CR 107.4c]: https://yawgatog.com/resources/magic-rules/#R1074c
    SpendAsAnyColor(Filter),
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
    /// type, while `{C}` symbols still require colorless mana (see [CR 107.4c]). It is
    /// [`Governed::SpendAnyTypeToCast`] otherwise: whatever zone and cost the spell is cast from
    /// and for ([CR 609.4b]): "this affects only how the player may pay a cost." Made with
    /// [`When::AsUsual`] for "you". Case File Auditor.
    ///
    /// [CR 107.4c]: https://yawgatog.com/resources/magic-rules/#R1074c
    /// [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
    SpendAsAnyColorToCast(Filter),
    /// "All creatures able to block [objects] do so.": each creature able to block one of
    /// these attackers has, for each of them, a requirement to block it ([CR 509.1c]): "The
    /// defending player checks each creature they control to see whether it's affected by
    /// any requirements (effects that say a creature must block, or that it must block if
    /// some condition is met)." Made with [`When::AsUsual`]. Of the creature with the
    /// ability ([`Objects::This`]) or the one its Aura or Equipment is attached to
    /// ([`Objects::AttachedTo`]).
    ///
    /// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
    MustBlock(Objects),
    /// "[Objects] must be blocked if able": one requirement for each of these attackers,
    /// obeyed when one or more creatures block it ([CR 509.1c]): "If the number of
    /// requirements that are being obeyed is fewer than the maximum possible number of
    /// requirements that could be obeyed without disobeying any restrictions, the
    /// declaration of blockers is illegal." Made with [`When::AsUsual`], usually by an effect
    /// about its target for a turn.
    ///
    /// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
    MustBeBlocked(Objects),
    /// These attackers can be blocked only as `by` allows: by the creatures a filter accepts
    /// or refuses, by enough or few enough creatures, or by no creature with greater power
    /// ([CR 509.1b]). Made with [`When::AsUsual`]. Said of the creatures a filter accepts
    /// (`Objects::All` on the battlefield), the declaration of blockers reads it from the
    /// permanents and emblems that make it, as the Ring's "Your Ring-bearer ... can't be
    /// blocked by creatures with greater power." is.
    ///
    /// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
    BlockedBy { attackers: Objects, by: BlockedBy },
    /// These blockers can block only attackers accepted by the filter ([CR 509.1b]).
    /// Made with [`When::AsUsual`].
    ///
    /// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
    BlocksOnly {
        blockers: Objects,
        attackers: &'static Filter,
    },
    /// The creatures `Objects` names can attack as though they didn't have defender (see
    /// [CR 702.3b]). Made with [`When::AsUsual`]. Drowsing Tyrannodon (with a condition), Wall
    /// of One Thousand Cuts (this turn), High Alert, Assault Formation.
    ///
    /// [CR 702.3b]: https://yawgatog.com/resources/magic-rules/#R7023b
    AttackDespiteDefender(Objects),
    /// "[Objects] attacks each combat if able": a requirement of each of these creatures
    /// ([CR 508.1d]): "The active player checks each creature they control to see whether
    /// it's affected by any requirements (effects that say a creature attacks if able, or
    /// that it attacks if some condition is met)." Made with [`When::AsUsual`].
    ///
    /// [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
    MustAttack(Objects),
    /// "[Objects] blocks this turn if able": a requirement that each of these creatures blocks,
    /// whatever attacker it blocks ([CR 509.1c]): "The defending player checks each creature they
    /// control to see whether it's affected by any requirements (effects that say a creature must
    /// block, or that it must block if some condition is met)." One that is tapped or can't block
    /// any attacker can obey none, so the requirement asks nothing of it. [`Governed::MustBlock`]
    /// is about the attacker everyone must block, and [`Governed::BlocksIfAble`] names the one
    /// attacker. Made with [`When::AsUsual`]. Culvert Ambusher. "Attacks or blocks this turn if
    /// able" is this beside [`Governed::MustAttack`].
    ///
    /// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
    BlocksAnyIfAble(Objects),
    /// The creature an effect goaded ([CR 701.15b]): "A goaded creature attacks each combat
    /// if able and attacks a player other than the controller of the permanent, spell, or
    /// ability that caused it to be goaded if able." Only [`crate::Effect::Goad`] starts it,
    /// as [`GOADED`], on each creature it goads until the goading player's next turn, so it
    /// names no objects: each effect that started it is about one creature and was made by
    /// one player.
    ///
    /// [CR 701.15b]: https://yawgatog.com/resources/magic-rules/#R70115b
    Goaded,
    /// "[Creatures] can't attack or block alone": a restriction on each of these creatures
    /// as an attacker if `attack`, and as a blocker if `block`, broken when it is the only
    /// creature declared ([CR 508.1c]): "The active player checks each creature they control
    /// to see whether it's affected by any restrictions (effects that say a creature can't
    /// attack, or that it can't attack unless some condition is met)." And blocking
    /// ([CR 509.1b]): "If any restrictions are being disobeyed, the declaration of blockers
    /// is illegal." Made with [`When::AsUsual`].
    ///
    /// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
    /// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
    Alone {
        attack: bool,
        block: bool,
        creatures: Objects,
    },
    /// "No more than [n] creatures can attack each combat", and the same of blocking: a
    /// restriction on the declaration as a whole ([CR 508.1c], [CR 509.1b]), at most
    /// `attackers` attackers and at most `blockers` blockers where each is given. Made with
    /// [`When::AsUsual`] for each player.
    ///
    /// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
    /// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
    CombatLimit {
        attackers: Option<u8>,
        blockers: Option<u8>,
    },
    /// "Creatures can't attack you unless their controller pays [cost] for each creature they
    /// control that's attacking you": a cost to attack the players it applies to, paid once
    /// for each creature attacking them ([CR 508.1h]): "If any of the chosen creatures require
    /// paying costs to attack, or if any optional costs to attack were chosen, the active
    /// player determines the total cost to attack." A requirement to attack that only paying
    /// it could obey need not be ([CR 508.1d]): "If a creature can't attack unless a player
    /// pays a cost, that player is not required to pay that cost". Made with
    /// [`When::AsUsual`] for "you".
    ///
    /// [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
    /// [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
    AttackCost(ManaCost),
    /// "Creatures can't attack you or planeswalkers you control unless their controller pays [cost]
    /// for each of those creatures": [`Governed::AttackCost`], owed too for each creature that
    /// attacks a planeswalker the player controls ([CR 508.1h]): "If any of the chosen creatures
    /// require paying costs to attack, or if any optional costs to attack were chosen, the active
    /// player determines the total cost to attack." Attacking a battle costs nothing. Made with
    /// [`When::AsUsual`] for "you", as Archangel of Tithes says it while it is untapped.
    ///
    /// [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
    AttackCostWithPlaneswalkers(ManaCost),
    /// "Creatures can't block unless their controller pays [cost] for each of those creatures": a
    /// cost to block, paid once for each creature that blocks, however many attackers it blocks
    /// ([CR 509.1d]): "If any of the chosen creatures require paying costs to block, the
    /// defending player determines the total cost to block." A requirement to block need not be
    /// obeyed by paying it ([CR 509.1c]): "If a creature can't block unless a player pays a cost,
    /// that player is not required to pay that cost". Made with [`When::AsUsual`] for each player,
    /// as Archangel of Tithes says it while it is attacking. The cost must be generic mana, as on
    /// every such card: a colored symbol could be paid with life ([`Governed::LifeForMana`]),
    /// which this payment does not ask.
    ///
    /// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
    /// [CR 509.1d]: https://yawgatog.com/resources/magic-rules/#R5091d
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
    /// "If you would pay life while your library has at least that many cards in it, exile that
    /// many cards from the top of your library instead." (Ashiok, Wicked Manipulator). No life is
    /// lost, and a player still can't pay more than they have (see CR 119.4).
    PayLifeFromLibrary,
    /// Matching spells can't be cast from these zones (see CR 601.3).
    CastFromZone { zones: ZoneSet, spells: Filter },
    /// Matching cards in these zones can't enter the battlefield (see CR 101.2).
    EnterFromZone { objects: Filter, from: ZoneSet },
    /// "[Objects] attacks [player] this turn if able": a requirement of each of these creatures
    /// ([CR 508.1d]): "The active player checks each creature they control to see whether
    /// it's affected by any requirements (effects that say a creature attacks if able, or
    /// that it attacks if some condition is met)." It is obeyed only by attacking one of the
    /// rule change's `players`, read for the creature's owner as "you": the player who made a
    /// token is its owner ([CR 111.2]), so the copies encore makes must attack an opponent of
    /// the player who activated it (Trove Tracker, Briarblade Adept). Made with
    /// [`When::AsUsual`] by a resolving effect about the creatures it names.
    ///
    /// [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
    /// [CR 111.2]: https://yawgatog.com/resources/magic-rules/#R1112
    AttacksPlayerIfAble(Objects),
    /// "Each creature attacks each combat if able and attacks a player other than you if
    /// able": two requirements of each creature a filter accepts, whoever controls it
    /// ([CR 508.1d]), one obeyed by attacking and one by attacking a player other than the
    /// rule's player. They are goad's requirements without the designation (see
    /// [CR 701.15b]). A resolving effect starts it, with [`When::AsUsual`] for "you", and
    /// the declaration of attackers finds the creatures, so one that enters later has the
    /// requirements too.
    ///
    /// [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
    /// [CR 701.15b]: https://yawgatog.com/resources/magic-rules/#R70115b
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
    /// ([`crate::GraveyardGrant`]). Life is checked ([CR 119.4]): "If a cost or effect allows a player to pay an amount of life greater than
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
    /// Blocking these attacking creatures, as "This creature can't be blocked." and Kappa
    /// Cannoneer's "It can't be blocked this turn." say ([CR 509.1b]): "The defending player
    /// checks each creature they control to see whether it's affected by any restrictions
    /// (effects that say a creature can't block, or that it can't block unless some condition
    /// is met)." Made with [`When::AsUsual`], as the other combat restrictions are. The players
    /// are the attackers' controller: "you".
    /// Phantom Warrior and Slither Blade have it as a static ability.
    ///
    /// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
    BeBlocked(Objects),
    /// "[Blockers] block [attackers] this combat if able": for each pair of a blocker and an
    /// attacker these name, a requirement that the blocker block that attacker
    /// ([CR 509.1c]): "If the number of requirements that are being obeyed is fewer than the
    /// maximum possible number of requirements that could be obeyed without disobeying any
    /// restrictions, the declaration of blockers is illegal." A blocker that is tapped or
    /// can't block that attacker can obey none, so the requirement asks nothing of it. Only a
    /// resolving effect starts it, which settles both sides as it resolves (as a target and
    /// "this creature" are read then), so it is about one attacker even after that attacker
    /// changes. Made with [`When::AsUsual`]. Provoke says it of its target and its creature
    /// ([CR 702.39a]), Avalanche Tusker of "target creature" and "it", and Hunt Down and
    /// Rimehorn Aurochs of two targets.
    ///
    /// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
    /// [CR 702.39a]: https://yawgatog.com/resources/magic-rules/#R70239a
    BlocksIfAble {
        blockers: Objects,
        attackers: Objects,
    },
    /// These creatures assign combat damage as `by` says rather than equal to their power
    /// ([CR 510.1a]): "Each attacking creature and each blocking creature assigns combat
    /// damage equal to its power." Made with [`When::AsUsual`], for "you". Doran, the Siege
    /// Tower says it of each creature and Belligerent Brontodon of each creature you control
    /// (`Objects::All` on the battlefield, read from the permanents that say it), Rhox of
    /// itself, and Ophidian's trigger of itself for the turn.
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
    /// control another Giant." say. It is a restriction on attacking ([CR 508.1c]): "The active
    /// player checks each creature they control to see whether it's affected by any
    /// restrictions (effects that say a creature can't attack, or that it can't attack unless
    /// some condition is met)." It is also a restriction on blocking ([CR 509.1b]): "The
    /// defending player checks each creature they control to see whether it's affected by any
    /// restrictions (effects that say a creature can't block, or that it can't block unless
    /// some condition is met)." The rules read it wherever they read [`Governed::Attack`] with
    /// no defender condition and [`Governed::Block`], so one static ability says both, as
    /// Arrest's and Bound in Silence's first sentences do. The players are the creatures'
    /// controller: "you".
    ///
    /// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
    /// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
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
    /// instruction to suspect it does nothing to it ([CR 101.2]): "When a rule or effect allows or
    /// directs something to happen, and another effect states that it can’t happen, the “can’t”
    /// effect takes precedence." A creature that is suspected already stays so (see CR 614.17a).
    /// Airtight Alibi.
    ///
    /// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
    /// [CR 701.60a]: https://yawgatog.com/resources/magic-rules/#R70160a
    BecomeSuspected(Objects),
    /// Turning these permanents face up, by the special action ([CR 116.2b]) or by an effect
    /// ([`crate::Effect::TurnFaceUp`]). With [`When::Never`], "As long as enchanted creature is
    /// face down, it can't be turned face up.", as Unable to Scream says of what it enchants
    /// ([CR 101.2]): "When a rule or effect allows or directs something to happen, and another
    /// effect states that it can't happen, the "can't" effect takes precedence." A permanent that
    /// is face up can't be turned face up anyway, so the change needs no condition. Of
    /// [`Objects::All`], "Permanents your opponents control can't be turned face up", which Karlov
    /// Watchdog says during your turn.
    ///
    /// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
    /// [CR 116.2b]: https://yawgatog.com/resources/magic-rules/#R1162b
    TurnFaceUp(Objects),
    /// "The Aetherspark can't be attacked": creatures can't be declared attacking the
    /// planeswalker (see [CR 508.1c]). A creature an effect puts onto the battlefield attacking
    /// may still attack it ([CR 508.4c]): "A creature that's put onto the battlefield attacking or
    /// that is stated to be attacking isn't affected by requirements or restrictions that apply
    /// to the declaration of attackers." One that attacks it already goes on doing so. Made with
    /// [`When::Never`] for "you" as a static ability of the planeswalker, whose condition is
    /// the ability's own.
    ///
    /// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
    /// [CR 508.4c]: https://yawgatog.com/resources/magic-rules/#R5084c
    BeAttacked(Objects),
    /// "If a triggered ability of an Ally you control triggers, that ability triggers an
    /// additional time." ([CR 603.2d]): "An ability may state that a triggered ability triggers
    /// additional times. In this case, rather than simply determining that such an ability has
    /// triggered, determine how many times it should trigger, then that ability triggers that
    /// many times." `sources` says whose abilities, read for the controller of the permanent
    /// that says it ([`TriggerSources`]), and `cause` which triggers: any, or those a permanent
    /// entering the battlefield, a creature dying or a creature attacking caused
    /// ([`TriggerCause`]). Each static
    /// ability that says it adds one, so two make an ability trigger three times. A delayed
    /// triggered ability is not one its source has, so it is left alone. Made with
    /// [`When::AsUsual`] for "you", as Katara, the Fearless, Starfield Vocalist, Traveling
    /// Chocobo and Cloud, Midgar Mercenary say it. An Equipment may give it to the creature it is
    /// attached to, as The Masamune does. With `spells`, the filter of
    /// [`TriggerSources::Permanents`] is read of spells you control too, and with `another`,
    /// the abilities of the permanent that says it are left out: Echoes of Eternity's "a
    /// colorless spell you control or another colorless permanent you control"
    /// ([CR 112.1]): "A spell is a card on the stack." A copy of a spell is one too, so storm,
    /// cascade and "when you cast this spell" count.
    ///
    /// [CR 603.2d]: https://yawgatog.com/resources/magic-rules/#R6032d
    /// [CR 112.1]: https://yawgatog.com/resources/magic-rules/#R1121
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
    /// "You may cast cards exiled with this creature": a permission to cast each card its linked
    /// abilities exiled ([CR 607.2a]), for as long as the card stays in exile, this permanent
    /// stays on the battlefield and the static ability's condition holds ([CR 601.3]): "A player
    /// can begin to cast a spell only if a rule or effect allows that player to cast it". With
    /// `flash`, "you may cast them as though they had flash", and with `any_mana`, "mana of any
    /// type can be spent to cast those spells", for their `{C}` symbols too. Made with
    /// [`When::AsUsual`] for "you", as Azula, Cunning Usurper says it during your turn.
    ///
    /// With `lands`, "you may play cards exiled with this creature": their land cards too, each
    /// as one of the player's land plays (see [CR 305.9]). With `pay_life`, "if you cast a spell
    /// this way, pay life equal to its mana value rather than pay its mana cost", an alternative
    /// cost (see [CR 118.9]), so no other may be paid for it. Valgavoth, Terror Eater says both.
    ///
    /// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
    /// [CR 305.9]: https://yawgatog.com/resources/magic-rules/#R3059
    /// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
    /// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
    CastExiledWithThis {
        flash: bool,
        any_mana: bool,
        lands: bool,
        pay_life: bool,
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
}
