//! Prelude functions that compose the card vocabulary.

mod discover;

mod of_itself;
pub use of_itself::{
    ATTACHED_CANT_BE_SACRIFICED, ATTACHED_CANT_BE_TURNED_FACE_UP, ATTACHED_CANT_BECOME_SUSPECTED,
    ATTACHED_CANT_CREW, ATTACHED_CANT_TRANSFORM, CANT_BE_ATTACKED, CANT_BE_SACRIFICED,
    KEEPS_DAMAGE, MAY_STAY_TAPPED, you_cant_sacrifice,
};

use crate::ManaGain;
use crate::continuous::{Replacement, Rewrite};
use crate::effect::build::{
    choose, exists, its_controller, permanents, return_to_hand, sequence, unless_pays,
};
use crate::mana::Hybrid;
use crate::{
    Ability, Amount, Assigns, BlockedBy, CardDef, Colors, Comparison, Condition, Cost, CostPart,
    CounterKind, CrewPower, Duration, Effect, Filter, Governed, KeywordEffect, LayerSpec, ManaCost,
    Modification, Objects, PlayerRules, Players, Prompt, Purpose, PutOnto, RuleChange, Span,
    SpecIx, Subtype, SubtypeWord, Supertypes, Tally, TargetSpec, Trigger, Types, When, Zone,
};

mod attacked;
pub use attacked::{
    IS_BEING_ATTACKED, OPPONENTS_BEING_ATTACKED, PLAYERS_BEING_ATTACKED,
    THAT_PLAYER_HAS_AN_UNATTACKED_OPPONENT,
};
mod low_life;
pub use low_life::{AN_OPPONENT_IS_BELOW_HALF_LIFE, IS_BELOW_HALF_LIFE, OPPONENTS_BELOW_HALF_LIFE};
mod attacking_player;
pub use attacking_player::ATTACKING_PLAYER;
mod damage;
pub use damage::{damage_at_least, damage_plus, damage_times};
mod deaths;
pub use deaths::another_owned_creature_dies;
mod most_cards;
pub use most_cards::{A_PLAYER_HAS_MOST_CARDS, HOLDS_MOST_CARDS, THE_PLAYER_WITH_MOST_CARDS};
mod spell_mastery;
pub use spell_mastery::spell_mastery;

mod unprinted;
pub use unprinted::{unprinted_token, unprinted_token_with_cost};

/// The creature subtype and the printed 0/0 black Army token for an amass instruction.
#[derive(Clone, Copy, Debug)]
pub struct Army {
    /// The subtype the chosen Army gains if it lacks it.
    pub subtype: SubtypeWord,
    /// The predefined token created when the player controls no Army.
    pub token: &'static CardDef,
}

impl Army {
    /// Pairs a creature subtype with the token that amassing that subtype creates.
    pub const fn new(subtype: Subtype, token: &'static CardDef) -> Self {
        Self {
            subtype: SubtypeWord::new(subtype),
            token,
        }
    }
}

/// Amass the given subtype, putting `n` +1/+1 counters on the Army you choose.
pub const fn amass(army: Army, n: u8) -> Effect {
    Effect::Amass {
        player: Players::You,
        army,
        count: Amount::Fixed(n),
    }
}

/// The largest N of [`bolster`].
pub const BOLSTER_MOST: u8 = 10;

/// Bolster's instructions, by N. A const fn cannot make a static of its argument, so each N
/// has its entry here; the entry at 0 is never used.
static BOLSTER: [KeywordEffect; BOLSTER_MOST as usize + 1] = {
    let mut effects = [KeywordEffect::Bolster {
        player: Players::You,
        count: Amount::Fixed(0),
    }; BOLSTER_MOST as usize + 1];
    let mut n: u8 = 1;
    while n <= BOLSTER_MOST {
        effects[n as usize] = KeywordEffect::Bolster {
            player: Players::You,
            count: Amount::Fixed(n),
        };
        n += 1;
    }
    effects
};

/// "Bolster N" ([`KeywordEffect::Bolster`]), as "When this creature enters, bolster 2."
/// (Sandsteppe Scavenger) or "Bolster 4." (Dromoka's Gift) say. N runs from 1 to
/// [`BOLSTER_MOST`]; a larger N fails to build.
pub const fn bolster(n: u8) -> Effect {
    assert!(n >= 1 && n <= BOLSTER_MOST, "bolster runs from 1 to 10");
    Effect::Keyword(&BOLSTER[n as usize])
}

/// The largest N of [`connives_n`].
pub const CONNIVE_MOST: u8 = 10;

/// "This creature connives N", by N. A const fn cannot make a static of its argument, so each N
/// has its entry here; the entry at 0 is never used.
static CONNIVE: [KeywordEffect; CONNIVE_MOST as usize + 1] = {
    let mut effects = [KeywordEffect::Connive {
        objects: Objects::This,
        count: Amount::Fixed(0),
    }; CONNIVE_MOST as usize + 1];
    let mut n: u8 = 1;
    while n <= CONNIVE_MOST {
        effects[n as usize] = KeywordEffect::Connive {
            objects: Objects::This,
            count: Amount::Fixed(n),
        };
        n += 1;
    }
    effects
};

/// "[Objects] connives" ([`KeywordEffect::Connive`] of one), as "Whenever a player casts their
/// second spell each turn, this creature connives." (Ledger Shredder) or "When this creature
/// enters, it connives." (Raffine's Informant) say. A const fn cannot make a static of its
/// argument, so it takes [`Objects::This`] only; a card that tells other objects to connive
/// writes `Effect::Keyword(&KeywordEffect::Connive { .. })` itself.
pub const fn connives(objects: Objects) -> Effect {
    connives_n(objects, 1)
}

/// "[Objects] connives N" ([`KeywordEffect::Connive`]), N from 1 to [`CONNIVE_MOST`], of
/// [`Objects::This`] only, as [`connives`] says.
pub const fn connives_n(objects: Objects, n: u8) -> Effect {
    assert!(
        matches!(objects, Objects::This),
        "connives names this object: write KeywordEffect::Connive for any other"
    );
    assert!(n >= 1 && n <= CONNIVE_MOST, "connive runs from 1 to 10");
    Effect::Keyword(&CONNIVE[n as usize])
}

/// "Learn." ([`KeywordEffect::Learn`] of the ability's controller), as Eyetwitch's "When this
/// creature dies, learn." and Sparring Regimen's attack trigger say.
pub const fn learn() -> Effect {
    Effect::Keyword(&KeywordEffect::Learn(Players::You))
}

/// "Clash with an opponent." ([`KeywordEffect::Clash`]), as Whirlpool Whelm and Broken
/// Ambitions say before "If you win, ...".
pub const fn clash_with_an_opponent() -> Effect {
    Effect::Keyword(&KeywordEffect::Clash {
        opponent: Players::EachOpponent,
    })
}

static POPULATE: KeywordEffect = KeywordEffect::Populate {
    player: Players::You,
};

/// "Populate" ([`KeywordEffect::Populate`]), as Rootborn Defenses and Vitu-Ghazi Guildmage
/// say: "Create a token that's a copy of a creature token you control."
pub const fn populate() -> Effect {
    Effect::Keyword(&POPULATE)
}

/// The largest N of [`firebending`].
pub const FIREBENDING_MOST: u8 = 10;

/// Firebending's mana, by N. A const fn cannot make a static of its argument, so each N has its
/// entry here; the entry at 0 is never used.
static FIREBENDING: [Effect; FIREBENDING_MOST as usize + 1] = {
    let mut effects = [firebending_mana(Amount::Fixed(0)); FIREBENDING_MOST as usize + 1];
    let mut n: u8 = 1;
    while n <= FIREBENDING_MOST {
        effects[n as usize] = firebending_mana(Amount::Fixed(n));
        n += 1;
    }
    effects
};

/// "Firebending N" ([`Ability::firebending`]): "Whenever this creature attacks, add N {R}. This
/// mana lasts until end of combat." Zuko, Exiled Prince has firebending 3 and Fire Sages
/// firebending 1. N runs from 1 to [`FIREBENDING_MOST`]; a larger N fails to build.
pub const fn firebending(n: u8) -> Ability {
    assert!(
        n >= 1 && n <= FIREBENDING_MOST,
        "firebending runs from 1 to 10"
    );
    Ability::firebending(&FIREBENDING[n as usize])
}

/// Firebending's mana of `amount` {R} ([`crate::ManaGain::Kept`]), for "Firebending
/// X, where X is this creature's power" (Firebending Student):
/// `Ability::firebending(&firebending_mana(Amount::Power(Objects::This)))`.
pub const fn firebending_mana(amount: Amount) -> Effect {
    Effect::Mana(ManaGain::Kept {
        player: Players::You,
        color: crate::ManaColor::Red,
        amount,
        until: Duration::EndOfCombat,
    })
}

/// Matches an instant or sorcery spell or card.
pub const fn instant_or_sorcery() -> Filter {
    Filter::Types(Types::INSTANT.union(Types::SORCERY))
}

/// "Your commander" in the command zone, as Command Beacon's "Put your commander into your hand
/// from the command zone" names it: the cards in the command zone that are commanders you own
/// (see CR 903.3d). A commander anywhere else is not among them.
pub const fn your_commander_in_command_zone() -> Objects {
    Objects::All {
        zone: Zone::Command,
        filter: Filter::YOUR_COMMANDER_CARD,
    }
}

/// "Put your commander into your hand from the command zone", as Command Beacon says. A player
/// with two commanders there puts one of them ([CR 702.124e]): "If an effect causes you to
/// perform an action on your commander and it could affect both, you choose which it refers to
/// at the time the effect is applied."
///
/// [CR 702.124e]: https://yawgatog.com/resources/magic-rules/#R702124e
pub const PUT_YOUR_COMMANDER_INTO_YOUR_HAND: Effect = sequence(&[
    choose(
        Players::You,
        your_commander_in_command_zone(),
        Prompt::new(Purpose::Choose).most(1),
    ),
    return_to_hand(Objects::Those),
]);

/// "If you control your commander", as lieutenant abilities ask: whether a permanent you
/// control is a commander you own (see CR 903.3d). One of two commanders is enough
/// ([CR 702.124e]): "If an effect refers to your commander while you have two commanders, it
/// refers to either one."
///
/// [CR 702.124e]: https://yawgatog.com/resources/magic-rules/#R702124e
pub const YOU_CONTROL_YOUR_COMMANDER: Condition = exists(&permanents(YOUR_COMMANDER));

/// The permanents [`YOU_CONTROL_YOUR_COMMANDER`] looks for: commanders you own and control.
pub const YOUR_COMMANDER: Filter = Filter::All(&[
    Filter::Commander,
    Filter::Owned(&Players::You),
    Filter::Whose(&Players::You),
]);

/// "A spell that targets this creature" ([`Filter::Targets`] of the source): heroic's, as
/// Akroan Skyguard's and Gnarlback Rhino's "Whenever you cast a spell that targets this
/// creature" say, and Icefall Regent's "Spells your opponents cast that target this creature".
pub const fn targets_this() -> Filter {
    Filter::Targets {
        what: &crate::Recipients::Permanents(Objects::This),
        only: false,
    }
}

/// Matches a creature you control.
pub const fn creature_you_control() -> Filter {
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)])
}

/// Earthbend's target, "target land you control" (see CR 701.66a), for an ability whose
/// effect is an [`Effect::Earthbend`] of it (Earthbending Lesson, Badgermole Cub).
pub const fn earthbend_target() -> TargetSpec {
    TargetSpec::permanent(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ]))
}

/// Matches an attacking or blocking creature, as Divine Verdict's "Destroy target attacking or
/// blocking creature" and Eiganjo, Seat of the Empire's channel ability say.
pub const fn attacking_or_blocking() -> Filter {
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
    ])
}

/// Matches a nonbasic land (Wasteland, Blood Moon).
pub const fn nonbasic_land() -> Filter {
    Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
    ])
}

/// Tap and sacrifice this permanent to pay the activation cost.
pub const fn tap_and_sacrifice() -> Cost {
    Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE])
}

/// Backup, from what it does: `backup(&sequence(&backup_effects(n, grants)))`. It triggers when
/// this creature enters and targets a creature ([`backup_effects`] quotes the rule).
///
/// The card file writes each `&`, because a `const fn` cannot return a `'static` borrow of a
/// value it computes. Guardian Scalelord, Consuming Aetherborn and Fearless Skald have it.
pub const fn backup(effect: &'static Effect) -> Ability {
    const CREATURE: TargetSpec = TargetSpec::creature();
    Ability::triggered(&Trigger::ENTERS)
        .target(&CREATURE)
        .effect(effect)
}

/// What backup N does, for [`backup`] ([CR 702.165a]): "“Backup N” means “When this creature
/// enters, put N +1/+1 counters on target creature. If that's another creature, it also gains
/// the non-backup abilities of this creature printed below this one until end of turn.”"
/// `grants` are those abilities as modifications: keywords, and [`Modification::grant`] for an
/// ability the face lists in [`crate::Face::grants`]. Only abilities printed on the card are
/// granted ([CR 702.165c]), and which they are is fixed as the ability is put on the stack
/// ([CR 702.165d]), which holds because `grants` are the face's printed definitions. When the
/// target is the creature itself, [`Objects::Other`] leaves the grants out and only the
/// counters are put.
///
/// [CR 702.165a]: https://yawgatog.com/resources/magic-rules/#R702165a
/// [CR 702.165c]: https://yawgatog.com/resources/magic-rules/#R702165c
/// [CR 702.165d]: https://yawgatog.com/resources/magic-rules/#R702165d
pub const fn backup_effects(n: u8, grants: &'static [Modification]) -> [Effect; 2] {
    const TARGET: Objects = Objects::Target(SpecIx::new(0));
    [
        Effect::AddCounters {
            objects: TARGET,
            kind: CounterKind::PlusOne,
            count: Amount::Fixed(n),
        },
        Effect::Modify {
            objects: Objects::Other(&TARGET),
            modifications: grants,
            duration: Duration::EndOfTurn,
        },
    ]
}

/// When this permanent enters, do `effect`.
pub const fn when_enters(effect: &'static Effect) -> Ability {
    Ability::triggered(&Trigger::ENTERS).effect(effect)
}

/// When you unlock this door, do `effect`: of the half of a Room that has the ability.
pub const fn when_unlocked(effect: &'static Effect) -> Ability {
    Ability::triggered(&Trigger::UNLOCKS_THIS_DOOR).effect(effect)
}

/// When this permanent leaves the battlefield, do `effect`. A card whose one printed ability is
/// "When this creature enters or leaves the battlefield, [effect]" (Keldon Marauders, Aven
/// Riftwatcher) lists `when_enters(effect)` and then `when_leaves(effect).in_paragraph_before()`
/// with the same `&'static Effect`: two triggered abilities behave as the printed one does, and
/// the renderer says them as one sentence.
pub const fn when_leaves(effect: &'static Effect) -> Ability {
    Ability::triggered(&Trigger::LEAVES).effect(effect)
}

/// Whenever this creature attacks, do `effect`.
pub const fn whenever_attacks(effect: &'static Effect) -> Ability {
    Ability::triggered(&Trigger::ATTACKS).effect(effect)
}

/// Battalion: "Battalion — Whenever this creature and at least two other creatures attack,
/// [effect]" ([`Trigger::BATTALION`]), as Boros Elite and Firemane Avenger say.
pub const fn battalion(effect: &'static Effect) -> Ability {
    Ability::triggered(&Trigger::BATTALION)
        .effect(effect)
        .battalion()
}

/// Pack tactics: "Whenever this creature attacks, if you attacked with creatures with total power 6
/// or greater this combat, [effect]" ([`Condition::AttackedWithTotalPower`]), as Gnoll Hunter and
/// Werewolf Pack Leader say.
pub const fn pack_tactics(effect: &'static Effect) -> Ability {
    whenever_attacks(effect).only_if(&Condition::AttackedWithTotalPower(Players::You, 6))
}

/// Do `effect` unless the first target's controller pays `mana`.
pub const fn unless_its_controller_pays(effect: &'static Effect, mana: ManaCost) -> Effect {
    unless_pays(effect, its_controller(), mana)
}

/// The search of partner with's trigger ([CR 702.124j]): "target player may search their
/// library for a card named [name], reveal it, put it into their hand, then shuffle." Oracle's
/// reminder text says it shorter: "target player may put [name] into their hand from their
/// library, then shuffle." Pass it to [`partner_with_trigger`] inside
/// `may(target_player(), &partner_with_search(name))`.
///
/// [CR 702.124j]: https://yawgatog.com/resources/magic-rules/#R702124j
pub const fn partner_with_search(name: &'static str) -> Effect {
    Effect::Search {
        player: crate::effect::build::target_player(),
        filter: Filter::Named(name),
        count: Amount::Fixed(1),
        found: crate::Found::RevealToHand,
    }
}

/// Partner with's second ability ([CR 702.124j]): "When this permanent enters, target player
/// may search their library for a card named [name], reveal it, put it into their hand, then
/// shuffle." `effect` is `may(target_player(), &partner_with_search(name))`. The face lists it
/// right after `Ability::commander_keyword(CommanderKeyword::PartnerWith(name))`, whose line
/// says both, as Amy Pond and Pir, Imaginative Rascal do.
///
/// [CR 702.124j]: https://yawgatog.com/resources/magic-rules/#R702124j
pub const fn partner_with_trigger(effect: &'static Effect) -> Ability {
    Ability::triggered(&Trigger::ENTERS)
        .target(&const { TargetSpec::player() })
        .effect(effect)
}

/// "[Creatures] can attack as though it didn't have defender": the rule change of Drowsing
/// Tyrannodon, Wall of One Thousand Cuts and High Alert. Its players are the creatures'
/// controller, read for the rule's source ([`Players::You`]).
pub const fn attack_despite_defender(creatures: Objects) -> RuleChange {
    RuleChange {
        players: Players::You,
        what: Governed::AttackDespiteDefender(creatures),
        when: When::AsUsual,
    }
}

/// "[Creatures] assign(s) combat damage equal to [its] toughness rather than [its] power",
/// "... assigns no combat damage" and "You may have this creature assign its combat damage as
/// though it weren't blocked.": the rule change of Doran, the Siege Tower, Ophidian (for the
/// turn) and Rhox. Its players are the creatures' controller, read for the rule's source
/// ([`Players::You`]).
pub const fn assigns_combat_damage(creatures: Objects, by: Assigns) -> RuleChange {
    RuleChange {
        players: Players::You,
        what: Governed::AssignsCombatDamage { creatures, by },
        when: When::AsUsual,
    }
}

/// "[Creatures] station permanents using [their] toughness rather than [their] power.": the rule
/// change of Tapestry Warden, for the player who controls it.
pub const fn stations_with_toughness(creatures: Objects) -> RuleChange {
    RuleChange {
        players: Players::You,
        what: Governed::StationsWith {
            creatures,
            by: Assigns::Toughness,
        },
        when: When::AsUsual,
    }
}

/// "[Creature] stations Spacecraft as though its power were tripled", with 3: the rule change of
/// Sulu, Heroic Helmsman, for the player who controls the creature.
pub const fn stations_with_power_times(factor: u8) -> RuleChange {
    RuleChange {
        players: Players::You,
        what: Governed::StationsWithPowerTimes {
            creatures: Objects::This,
            factor,
        },
        when: When::AsUsual,
    }
}

/// "[Creature] saddles Mounts and crews Vehicles as though its power were N greater." or "... using
/// its toughness rather than its power.": the rule change of Cloudspire Captain and Interface Ace,
/// for the player who controls the creature. With [`CrewPower::PlusToCrew`] it is Hotshot
/// Mechanic's "[Creature] crews Vehicles as though its power were N greater.", and with
/// [`CrewPower::ToughnessToCrew`] Giant Ox's "... using its toughness rather than its power."
/// Sulu, Heroic Helmsman's "... crews Vehicles as though his power were tripled" is
/// [`CrewPower::Times`], beside [`stations_with_power_times`].
pub const fn crews_with(creatures: Objects, by: CrewPower) -> RuleChange {
    RuleChange {
        players: Players::You,
        what: Governed::CrewsWith { creatures, by },
        when: When::AsUsual,
    }
}

/// "[Attackers] can't be blocked by [...]", "except by [...]" or "by more than N creatures":
/// the rule change of Juggernaut's "This creature can't be blocked by Walls.", Charging
/// Rhino's "This creature can't be blocked by more than one creature." and the Ring's "Your
/// Ring-bearer ... can't be blocked by creatures with greater power." Its players are the
/// attackers' controller, read for the rule's source ([`Players::You`]).
pub const fn blocked_by(attackers: Objects, by: BlockedBy) -> RuleChange {
    RuleChange {
        players: Players::You,
        what: Governed::BlockedBy { attackers, by },
        when: When::AsUsual,
    }
}

/// "[Players] can't gain life [duration]" from a resolving spell or ability: Skullcrack's
/// "Players can't gain life this turn" ([`Duration::EndOfTurn`]), and Stigma Lasher's and
/// Screaming Nemesis's "that player can't gain life for the rest of the game"
/// ([`Duration::Indefinite`]), which lasts after its source leaves the battlefield. A static
/// "Players can't gain life." is [`Ability::rule_change`] of
/// [`PlayerRules::CANT_GAIN_LIFE`].
///
/// # Panics
///
/// At compile time, for players with no rule change below: you, each opponent, each player,
/// that player, and the first four targets.
pub const fn cant_gain_life(players: Players, duration: Duration) -> Effect {
    const fn of(players: Players) -> RuleChange {
        RuleChange {
            players,
            what: Governed::Player(PlayerRules::CANT_GAIN_LIFE),
            when: When::AsUsual,
        }
    }
    static YOU: RuleChange = of(Players::You);
    static OPPONENTS: RuleChange = of(Players::EachOpponent);
    static EVERYONE: RuleChange = of(Players::EachPlayer);
    static THAT_PLAYER: RuleChange = of(Players::ThatPlayer);
    static TARGETS: [RuleChange; 4] = [
        of(Players::Target(SpecIx::new(0))),
        of(Players::Target(SpecIx::new(1))),
        of(Players::Target(SpecIx::new(2))),
        of(Players::Target(SpecIx::new(3))),
    ];
    let rule = match players {
        Players::You => &YOU,
        Players::EachOpponent => &OPPONENTS,
        Players::EachPlayer => &EVERYONE,
        Players::ThatPlayer => &THAT_PLAYER,
        Players::Target(n) if (n.get() as usize) < TARGETS.len() => &TARGETS[n.get() as usize],
        Players::Target(_)
        | Players::YouAndTarget(_)
        | Players::ControllerOf(_)
        | Players::OpponentsOfController(_)
        | Players::OwnerOf(_)
        | Players::SubgameNonwinners
        | Players::ClashOpponent
        | Players::RightOfController
        | Players::OneOfChosen
        | Players::OtherChosen
        | Players::YouAndChosen
        | Players::Unable
        | Players::OpponentsUnable
        | Players::SacrificedThisWay
        | Players::LostLifeThisTurn
        | Players::TargetOrController(_)
        | Players::DamagedOpponents
        | Players::DamagedThisWay
        | Players::Unpaid
        | Players::WithNumber(_)
        | Players::DidntDiscard(_)
        | Players::DidntDiscardCount { .. }
        | Players::DealtCombatDamageByThisThisTurn
        | Players::AttackedByThisTurn(_)
        | Players::OpponentsWhoAttackedYou
        | Players::OpponentsWho(_)
        | Players::OpponentsControllingMore(_)
        | Players::EachOther(_)
        | Players::Enchanted
        | Players::DefendingPlayer
        | Players::GiftRecipient
        | Players::Chosen
        | Players::MostLife
        | Players::LeastLife
        | Players::Who(..) => {
            panic!("cant_gain_life has no rule change for these players")
        }
    };
    Effect::ChangeRule { rule, duration }
}

/// "This creature enters tapped with [count] [kind] counters on it" (see CR 614.1c), as
/// Tonberry ("enters tapped with a stun counter on it"), Sleep-Cursed Faerie and Baloth Prime
/// say: the two replacement effects [`Replacement::ENTERS_TAPPED`] and `counters`, a
/// [`Replacement::enters_with_counters`], printed as one sentence. Put both in the face's
/// abilities: `const ENTERS: [Ability; 2] = enters_tapped_with_counters(&...)`, then
/// `ENTERS[0], ENTERS[1]`.
pub const fn enters_tapped_with_counters(counters: &'static Replacement) -> [Ability; 2] {
    assert!(
        matches!(counters.rewrite, Rewrite::EntersWithCounters(..)),
        "an enters-with-counters replacement"
    );
    [
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::replacing(counters).in_paragraph_before(),
    ]
}

/// The most devotion [`not_creature_below_devotion`] compares with: a two-color God's seven.
pub const DEVOTION_MOST: u8 = 7;

/// The colors a devotion of [`not_creature_below_devotion`] may count: each color alone, then
/// each pair of two colors, in [`Hybrid::PAIRS`]' order.
const DEVOTION_COLORS: [Colors; 15] = {
    let mut colors = [Colors::EACH[0]; 15];
    let mut i = 0;
    while i < 5 {
        colors[i] = Colors::EACH[i];
        i += 1;
    }
    while i < 15 {
        colors[i] = Colors(Hybrid::PAIRS[i - 5]);
        i += 1;
    }
    colors
};

/// The static abilities of [`not_creature_below_devotion`], by colors and devotion. A const fn
/// cannot make a static of its arguments, so each has its entry here.
static BELOW_DEVOTION: [[LayerSpec; DEVOTION_MOST as usize + 1]; 15] = {
    const NOT_CREATURE: &[Modification] = &[Modification::RemoveTypes(Types::CREATURE)];
    let blank = LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: NOT_CREATURE,
    };
    let mut specs = [[blank; DEVOTION_MOST as usize + 1]; 15];
    let mut c = 0;
    while c < 15 {
        let mut n: u8 = 0;
        while n <= DEVOTION_MOST {
            specs[c][n as usize].condition = Some(Condition::Compare(
                Amount::Devotion {
                    players: Players::You,
                    colors: DEVOTION_COLORS[c],
                },
                Comparison::LessThan,
                Amount::Fixed(n),
            ));
            n += 1;
        }
        c += 1;
    }
    specs
};

/// "As long as your devotion to [colors] is less than [n], this isn't a creature" (see
/// CR 700.5), the static ability of the Theros Gods: Purphoros, God of the Forge's "As long as
/// your devotion to red is less than five, Purphoros isn't a creature.", Heliod, Sun-Crowned's
/// to white, and a two-color God's, such as Athreos, God of Passage's "to white and black is
/// less than seven". It applies only on the battlefield, so the card is a creature card in
/// every other zone. Its type change applies in layer 4, before an effect that removes all
/// abilities applies in layer 6, so a God that loses all abilities still stops being a
/// creature while its devotion is low.
///
/// # Panics
///
/// At compile time, for `colors` that are not one color or two, or `n` over
/// [`DEVOTION_MOST`].
pub const fn not_creature_below_devotion(colors: Colors, n: u8) -> Ability {
    assert!(n <= DEVOTION_MOST, "a God compares with at most seven");
    let mut c = 0;
    while c < DEVOTION_COLORS.len() {
        if DEVOTION_COLORS[c].0 == colors.0 {
            return Ability::static_ability(&BELOW_DEVOTION[c][n as usize]);
        }
        c += 1;
    }
    panic!("devotion to one color or two")
}

/// "[This]'s power is equal to [amount]", a characteristic-defining ability's
/// [`Modification::DefinePt`] for the power alone, as Adeline, Resplendent Cathar's.
pub const fn power_is(amount: &'static Amount) -> Modification {
    Modification::DefinePt {
        power: Some(amount),
        toughness: None,
    }
}

/// "[This]'s toughness is equal to [amount]", a characteristic-defining ability's
/// [`Modification::DefinePt`] for the toughness alone, as People of the Woods's.
pub const fn toughness_is(amount: &'static Amount) -> Modification {
    Modification::DefinePt {
        power: None,
        toughness: Some(amount),
    }
}

/// "[This]'s power is equal to [amount] and its toughness is equal to [amount]", a
/// characteristic-defining ability's [`Modification::DefinePt`] for both, as Tarmogoyf's.
pub const fn pt_are(power: &'static Amount, toughness: &'static Amount) -> Modification {
    Modification::DefinePt {
        power: Some(power),
        toughness: Some(toughness),
    }
}

/// The greatest N of [`drain_each_opponent`].
pub const DRAIN_MOST: u8 = 5;

/// Each opponent loses N life and you gain the life lost this way, for N from 0 to
/// [`DRAIN_MOST`].
static DRAINS: [[Effect; 2]; DRAIN_MOST as usize + 1] = {
    let mut drains = [drain(0); DRAIN_MOST as usize + 1];
    let mut n: u8 = 1;
    while n <= DRAIN_MOST {
        drains[n as usize] = drain(n);
        n += 1;
    }
    drains
};

/// The two instructions of [`drain_each_opponent`] for `n`.
const fn drain(n: u8) -> [Effect; 2] {
    [
        Effect::LoseLife {
            player: Players::EachOpponent,
            amount: Amount::Fixed(n),
        },
        Effect::GainLife {
            player: Players::You,
            amount: Amount::ThatMany,
        },
    ]
}

/// "Each opponent loses N life and you gain life equal to the total life lost this way": the
/// gain reads [`Amount::ThatMany`], which after a loss of life by several players is the total
/// they lost, so an opponent who loses less (or none) gives less. Extort's payoff
/// ([`Ability::EXTORT`]) with N = 1, and Blood Tithe's "Each opponent loses 3 life. You gain
/// life equal to the life lost this way." with N = 3. N runs from 1 to [`DRAIN_MOST`]; a larger N fails to
/// build.
pub const fn drain_each_opponent(n: u8) -> Effect {
    assert!(n >= 1 && n <= DRAIN_MOST, "a drain runs from 1 to 5");
    Effect::Sequence(&DRAINS[n as usize])
}

/// "If you gained N or more life this turn" (Silversmote Ghoul's 3, Resplendent Angel's 5),
/// or for N = 1 "if you gained life this turn", which is read from whether you gained life at
/// all ([`crate::Tally::flag_test`]).
pub const fn you_gained_life_at_least(n: u8) -> Condition {
    Condition::Compare(
        Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(n),
    )
}

/// "If no spells were cast last turn", the daybound werewolves' front face (Afflicted
/// Deserter): no player cast a spell in the turn before this one.
pub const fn no_spells_last_turn() -> Condition {
    Condition::Compare(
        Amount::Tally(Players::EachPlayer, Tally::SpellsCast, Span::LastTurn),
        Comparison::Equal,
        Amount::Fixed(0),
    )
}

/// "If a player cast N or more spells last turn", the werewolves' back face with N = 2: the
/// most spells any one player cast in the turn before this one ([`Amount::Most`]).
pub const fn a_player_cast_at_least_last_turn(n: u8) -> Condition {
    Condition::Compare(
        Amount::Most(
            Players::EachPlayer,
            &Amount::Tally(Players::You, Tally::SpellsCast, Span::LastTurn),
        ),
        Comparison::AtLeast,
        Amount::Fixed(n),
    )
}

/// "If you've scried or surveilled this turn" (Desperate Futurescribe): either is enough, and doing
/// both changes nothing.
pub const fn you_scried_or_surveilled() -> Condition {
    const SCRIED: Condition = happened(Tally::Scried);
    const SURVEILLED: Condition = happened(Tally::Surveiled);
    const fn happened(tally: Tally) -> Condition {
        Condition::Compare(
            Amount::Tally(Players::You, tally, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )
    }
    Condition::Any(&[SCRIED, SURVEILLED])
}

/// "If you descended this turn" ([CR 700.11]): a permanent card was put into your graveyard
/// from anywhere this turn. Enterprising Scallywag and Stalactite Stalker ask it.
///
/// [CR 700.11]: https://yawgatog.com/resources/magic-rules/#R70011
pub const fn you_descended() -> Condition {
    Condition::Compare(
        Amount::Tally(Players::You, Tally::Descended, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(1),
    )
}

/// "At the beginning of each upkeep, if no spells were cast last turn, transform this
/// creature.": the front face of a werewolf of Innistrad (Afflicted Deserter, Village
/// Ironsmith and the other werewolves printed before daybound).
pub const fn werewolf_front() -> Ability {
    const UPKEEP: Trigger = Trigger::step(crate::TurnStep::Upkeep, Players::EachPlayer);
    const TRANSFORM: Effect = crate::effect::build::transform(Objects::This);
    const NO_SPELLS: Condition = no_spells_last_turn();
    Ability::triggered(&UPKEEP)
        .effect(&TRANSFORM)
        .only_if(&NO_SPELLS)
}

/// "At the beginning of each upkeep, if a player cast two or more spells last turn, transform
/// this creature.": the back face of those werewolves (Werewolf Ransacker).
pub const fn werewolf_back() -> Ability {
    const UPKEEP: Trigger = Trigger::step(crate::TurnStep::Upkeep, Players::EachPlayer);
    const TRANSFORM: Effect = crate::effect::build::transform(Objects::This);
    const TWO_SPELLS: Condition = a_player_cast_at_least_last_turn(2);
    Ability::triggered(&UPKEEP)
        .effect(&TRANSFORM)
        .only_if(&TWO_SPELLS)
}

/// The card a permanent became as it died, returned as an enchantment and nothing else.
static AS_AN_ENCHANTMENT: Effect = Effect::PutOntoBattlefield(&PutOnto {
    objects: Objects::TriggeredOnIn(Zone::Graveyard),
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[Modification::SetTypes(Types::ENCHANTMENT)],
    attacking_if: None,
    counters_if: None,
});

/// "When this dies, if it was a creature, return it to the battlefield under its owner's control.
/// It's an enchantment. (It's not a creature.)" Enduring Courage and the other Glimmers of its
/// cycle say it. It keeps its abilities, and dying as an enchantment later it doesn't return.
pub const fn returns_as_an_enchantment() -> Ability {
    Ability::triggered(&Trigger::DIES)
        .only_if(&Condition::Is(
            Objects::TriggeredOn,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&AS_AN_ENCHANTMENT)
}

/// "Until end of turn, that player can't cast spells, you may look at the top card of their library
/// any time, you may play the top card of their library, and you may spend mana as though it were mana
/// of any color to cast spells this way.", of the first target, an opponent. The card is played at the
/// time and for the costs it could be from the player's own hand ([CR 601.3]): "A player can begin to
/// cast a spell only if a rule or effect allows that player to cast it". The next card is seen once a
/// spell being cast is paid for (see CR 401.5). Xanathar, Guild Kingpin.
///
/// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
pub const PLAY_TOP_OF_THEIR_LIBRARY: Effect = Effect::Sequence(&[
    Effect::ChangeRule {
        rule: &RuleChange {
            players: Players::Target(SpecIx::new(0)),
            what: Governed::CastSpells(Filter::Any),
            when: When::Never,
        },
        duration: Duration::EndOfTurn,
    },
    Effect::ChangeRule {
        rule: &RuleChange {
            players: Players::You,
            what: Governed::PlayOpponentLibraryTop {
                opponent: Players::Target(SpecIx::new(0)),
                any_color: true,
            },
            when: When::AsUsual,
        },
        duration: Duration::EndOfTurn,
    },
]);
