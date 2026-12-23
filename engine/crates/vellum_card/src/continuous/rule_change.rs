//! Changes to the rules of the game rather than to objects' characteristics ([`RuleChange`]).

use crate::ZoneSet;
use crate::characteristics::Types;
use crate::cost::CostKeyword;
use crate::effect::{Amount, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::mana::ManaCost;

use super::PlayerRules;

mod ability_sources;
mod another_cost;
mod assigns;
mod blocked_by;
mod hand_size;
mod spell_cost;
mod when;
mod words;
pub use ability_sources::AbilitySources;
pub use assigns::Assigns;
pub use blocked_by::BlockedBy;
pub use hand_size::HandSize;
pub use spell_cost::SpellCost;
pub use when::When;
use words::{combat_words, cost_words, player_words, spells};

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

/// The rule change [`crate::Effect::Goad`] starts on each creature it goads ([`Governed::Goaded`]).
/// The game numbers it as any rule change an ability names, by its address.
pub static GOADED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Goaded,
    when: When::AsUsual,
};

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
    /// Casting the spells a filter accepts from `from`, or from any zone where it is `None`,
    /// for `cost` rather than their mana costs, as "You may cast spells from your hand without
    /// paying their mana costs." says: an alternative cost ([CR 118.9]): "Some spells have
    /// alternative costs. An alternative cost is a cost listed in a spell's text, or applied to
    /// it from another effect, that its controller may pay rather than paying the spell's mana
    /// cost." So X is 0 (see CR 107.3b), and it is never paid with another alternative cost
    /// (see CR 118.9a). Additional costs and cost increases are still paid. Made with
    /// [`When::AsUsual`] for normal timing, as with Omniscience and Rooftop Storm.
    /// [`When::AsInstant`] allows the cast as though the spell had flash when this
    /// alternative cost is used, as with Aluren.
    ///
    /// With `nth`, it is offered only for the nth of those spells each player casts in a turn,
    /// counted as [`Governed::SpellCosts`] counts them: every such spell the player has cast this
    /// turn, whatever was paid for it and whether or not the permanent that says this was there.
    /// With `own_turn`, it is offered to each player only during that player's own turn. "The
    /// first spell each player casts during each of their turns may be cast without paying its
    /// mana cost." (Weftwalking) is both.
    ///
    /// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
    AlternativeCost {
        spells: Filter,
        from: Option<crate::ids::Zone>,
        cost: ManaCost,
        nth: Option<u8>,
        own_turn: bool,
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
    /// "If a triggered ability of an Ally you control triggers, that ability triggers an
    /// additional time." ([CR 603.2d]): "An ability may state that a triggered ability triggers
    /// additional times. In this case, rather than simply determining that such an ability has
    /// triggered, determine how many times it should trigger, then that ability triggers that
    /// many times." The filter is of the source, a permanent, read for the controller of the
    /// permanent that says it, who must control the triggered ability too. Each permanent that
    /// says it adds one, so two make an ability trigger three times. A delayed triggered
    /// ability is not one its source has, so it is left alone. Made with [`When::AsUsual`] for
    /// "you", as Katara, the Fearless says it.
    ///
    /// [CR 603.2d]: https://yawgatog.com/resources/magic-rules/#R6032d
    TriggersAgain { sources: Filter },
    /// "You may cast cards exiled with this creature": a permission to cast each card its linked
    /// abilities exiled ([CR 607.2a]), for as long as the card stays in exile, this permanent
    /// stays on the battlefield and the static ability's condition holds ([CR 601.3]): "A player
    /// can begin to cast a spell only if a rule or effect allows that player to cast it". With
    /// `flash`, "you may cast them as though they had flash", and with `any_mana`, "mana of any
    /// type can be spent to cast those spells", for their `{C}` symbols too. Made with
    /// [`When::AsUsual`] for "you", as Azula, Cunning Usurper says it during your turn.
    ///
    /// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
    /// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
    CastExiledWithThis { flash: bool, any_mana: bool },
}

impl Governed {
    /// The objects this is about, if it names some: "this creature" of "This creature can't
    /// block.", "target creature" of "Target creature must be blocked this turn if able."
    pub const fn about(&self) -> Option<Objects> {
        match *self {
            Governed::ActivateLoyaltyAbilities(objects)
            | Governed::Block(objects)
            | Governed::UntapInUntapStep(objects)
            | Governed::UntapDuringUntapStepOf { objects, .. }
            | Governed::BlockAnyNumber(objects)
            | Governed::Attack {
                attackers: objects, ..
            }
            | Governed::Counter(objects)
            | Governed::MustBlock(objects)
            | Governed::MustBeBlocked(objects)
            | Governed::BeBlocked(objects)
            | Governed::BlockedBy {
                attackers: objects, ..
            }
            | Governed::AssignsCombatDamage {
                creatures: objects, ..
            }
            | Governed::BlocksOnly {
                blockers: objects, ..
            }
            | Governed::BlocksIfAble {
                blockers: objects, ..
            }
            | Governed::AttackDespiteDefender(objects)
            | Governed::MustAttack(objects)
            | Governed::AttacksPlayerIfAble(objects)
            | Governed::AttacksOthersIfAble(objects)
            | Governed::Alone {
                creatures: objects, ..
            }
            | Governed::AttackOrBlock(objects)
            | Governed::LegendRule(objects) => Some(objects),
            Governed::CastSpells(_)
            | Governed::SpellCap { .. }
            | Governed::CastNamed(_)
            | Governed::CastFromZone { .. }
            | Governed::EnterFromZone { .. }
            | Governed::TakeStep(_)
            | Governed::ActivateAbilities { .. }
            | Governed::CounterAny
            | Governed::PreventDamage { .. }
            | Governed::SpellCosts { .. }
            | Governed::AbilityCosts(_)
            | Governed::AlternativeCost { .. }
            | Governed::KeyedCost { .. }
            | Governed::Player(_)
            | Governed::Goaded
            | Governed::CombatLimit { .. }
            | Governed::AttackCost(_)
            | Governed::MaximumHandSize(_)
            | Governed::ExtraLandPlays(_)
            | Governed::PlayLandsFrom(_)
            | Governed::CastFromLibraryTop { .. }
            | Governed::TriggersAgain { .. }
            | Governed::CastExiledWithThis { .. }
            | Governed::SpendAsAnyColor(_) => None,
        }
    }
}

/// Affinity for artifacts ([`crate::Ability::affinity`]): "This spell costs {1} less to cast
/// for each artifact you control."
pub static AFFINITY_FOR_ARTIFACTS: RuleChange =
    RuleChange::costs_less_for_each(&Amount::Count(&Objects::All {
        zone: crate::ids::Zone::Battlefield,
        filter: Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
    }));

/// The sources a [`Governed::ActivateAbilities`] or [`Governed::CastNamed`] names, by their
/// names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Named {
    /// Those with the card name the permanent with the ability chose as it entered
    /// ([`Replacement::choose_as_enters`]), read from each source's copiable values: a copy
    /// of a card of that name has it, and a face-down permanent has no name
    /// ([CR 708.2a](https://yawgatog.com/resources/magic-rules/#R7082a)): it "becomes a 2/2
    /// face-down creature with no text, no name, no subtypes, and no mana cost."
    Chosen,
}

impl RuleChange {
    /// The rule can change which X values are legal by capping the spell's mana value.
    pub fn limits_cast_mana_value(&self) -> bool {
        self.when == When::Never
            && matches!(self.what, Governed::CastSpells(filter) if filter.has_cast_mana_value_limit())
    }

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

    /// The change in words, said of who it applies to, as in "player 1 casting sorceries
    /// as though they had flash": how a description of a game names it, as a save's record
    /// of what a checkpoint would lose does.
    #[allow(clippy::too_many_lines)] // One arm per rule a card may change.
    pub fn words(&self) -> String {
        match (self.what, self.when) {
            (
                Governed::SpellCap {
                    spells: filter,
                    limit,
                },
                _,
            ) => {
                format!("casting at most {limit} {} each turn", spells(filter))
            }
            (Governed::CastSpells(filter), When::OnlyAsSorcery) => {
                format!(
                    "casting {} only when they could cast a sorcery",
                    spells(filter)
                )
            }
            (Governed::CastSpells(filter), When::AsInstant) => {
                format!("casting {} as though they had flash", spells(filter))
            }
            (Governed::ActivateLoyaltyAbilities(_), When::OnlyAsSorcery) => {
                "with loyalty abilities to activate only as a sorcery".to_owned()
            }
            (Governed::ActivateLoyaltyAbilities(_), When::AsInstant) => {
                "with loyalty abilities to activate at instant speed".to_owned()
            }
            (Governed::CastSpells(filter), When::Never) => {
                format!("unable to cast {}", spells(filter))
            }
            (Governed::ActivateLoyaltyAbilities(_), When::Never) => {
                "with loyalty abilities that can't be activated".to_owned()
            }
            (Governed::UntapInUntapStep(_), When::Optionally) => {
                "with permanents they may choose not to untap during their untap step".to_owned()
            }
            (Governed::UntapInUntapStep(_), _) => {
                "with permanents that don't untap during their untap step".to_owned()
            }
            (Governed::LegendRule(_), _) => {
                "with permanents that the legend rule doesn't apply to".to_owned()
            }
            (Governed::BlockAnyNumber(_), _) => {
                "with creatures that can block any number of creatures".to_owned()
            }
            (Governed::Block(_), When::Never) => "with creatures that can't block".to_owned(),
            (Governed::Block(_), When::OnlyAsSorcery | When::AsInstant) => {
                "with creatures that block at a changed time".to_owned()
            }
            (Governed::Attack { .. }, When::Never) => {
                "with creatures that can't attack, or only some players".to_owned()
            }
            (Governed::AttackOrBlock(_), When::Never) => {
                "with creatures that can't attack or block".to_owned()
            }
            (Governed::AttackOrBlock(_), When::OnlyAsSorcery | When::AsInstant) => {
                "with creatures that attack and block at a changed time".to_owned()
            }
            (Governed::Attack { .. }, When::OnlyAsSorcery | When::AsInstant) => {
                "with creatures that attack at a changed time".to_owned()
            }
            (Governed::ActivateAbilities { sources, .. }, When::Never) => {
                format!("unable to activate the abilities of {}", sources.words())
            }
            (Governed::ActivateAbilities { .. }, When::OnlyAsSorcery | When::AsInstant) => {
                "with abilities of named sources to activate at a changed time".to_owned()
            }
            (Governed::CastFromZone { spells: filter, .. }, _) => {
                format!("unable to cast {} from certain zones", spells(filter))
            }
            (Governed::EnterFromZone { .. }, _) => {
                "with cards that can't enter the battlefield from certain zones".to_owned()
            }
            (Governed::CastNamed(_), When::Never | When::OnlyAsSorcery | When::AsInstant) => {
                "restricted in casting spells with a chosen name".to_owned()
            }
            (Governed::Counter(_), When::Never) => {
                "with a spell that can't be countered".to_owned()
            }
            (Governed::Counter(_), When::OnlyAsSorcery | When::AsInstant) => {
                "with a spell countered at a changed time".to_owned()
            }
            (
                Governed::SpellCosts {
                    spells: filter,
                    change,
                    nth,
                },
                _,
            ) => {
                let paid = cost_words(spells(filter), change);
                nth.map_or(paid.clone(), |n| {
                    format!("{paid}, for number {n} of them each turn")
                })
            }
            (Governed::AbilityCosts(cost), _) => format!(
                "paying {} less to activate the abilities of {}",
                cost.less,
                cost.sources.words()
            ),
            (
                Governed::AlternativeCost {
                    spells: filter,
                    nth,
                    own_turn,
                    ..
                },
                _,
            ) => {
                let mut words = format!("casting {} for an alternative cost", spells(filter));
                if let Some(n) = nth {
                    words = format!("{words}, for number {n} of them each turn");
                }
                if own_turn {
                    words.push_str(", on their own turn");
                }
                words
            }
            (
                Governed::KeyedCost {
                    spells: filter,
                    keyword,
                    ..
                },
                _,
            ) => {
                let keyword = keyword.words().0.to_lowercase();
                format!("casting {} with {keyword}", spells(filter))
            }
            (Governed::CounterAny, _) => {
                "with spells and abilities that can't be countered".to_owned()
            }
            (Governed::PreventDamage { combat_only: false }, _) => {
                "unable to prevent damage".to_owned()
            }
            (Governed::PreventDamage { combat_only: true }, _) => {
                "unable to prevent combat damage".to_owned()
            }
            (Governed::Player(changes), _) => player_words(changes),
            (Governed::MaximumHandSize(HandSize::Set(n)), _) => {
                format!("with a maximum hand size of {n}")
            }
            (Governed::MaximumHandSize(HandSize::Plus(n)), _) => {
                format!("with a maximum hand size adjusted by {n:+}")
            }
            (
                what @ (Governed::MustBlock(_)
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
                | Governed::AttackCost(_)),
                _,
            ) => combat_words(what),
            (Governed::TakeStep(step), When::Never) => format!("skipping their {step:?} steps"),
            (Governed::TakeStep(step), When::OnlyAsSorcery | When::AsInstant) => {
                format!("taking their {step:?} steps at a changed time")
            }
            (Governed::ExtraLandPlays(n), _) => {
                format!("able to play {n} additional lands each turn")
            }
            (Governed::PlayLandsFrom(zone), _) => {
                format!("able to play lands from their {zone:?}")
            }
            (
                Governed::CastFromLibraryTop {
                    spells: filter,
                    pay_life,
                },
                _,
            ) => {
                format!(
                    "able to cast {} from the top of their library{}",
                    spells(filter),
                    if pay_life {
                        " for life equal to their mana values"
                    } else {
                        ""
                    }
                )
            }
            (Governed::UntapDuringUntapStepOf { .. }, _) => {
                "with permanents that untap during other players' untap steps".to_owned()
            }
            (Governed::TriggersAgain { .. }, _) => {
                "with triggered abilities that trigger an additional time".to_owned()
            }
            (Governed::CastExiledWithThis { .. }, _) => {
                "able to cast the cards a permanent exiled".to_owned()
            }
            (Governed::SpendAsAnyColor(_), _) => {
                "spending mana as though it were mana of any color to activate some abilities"
                    .to_owned()
            }
            (_, When::AsUsual) => "with a rule changed in no way".to_owned(),
            (_, When::Optionally) => "with a rule they may choose not to follow".to_owned(),
        }
    }
}
