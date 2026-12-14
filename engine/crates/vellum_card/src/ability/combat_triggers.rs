//! Triggered combat keyword abilities: afflict N, melee, dethrone, training, ingest and
//! poisonous N.

use crate::continuous::{Duration, Modification};
use crate::counter::CounterKind;
use crate::effect::build::add_player_counters;
use crate::effect::{Amount, Comparison, Effect, Objects, Players};
use crate::filter::{Filter, Stat, StatValue};
use crate::trigger::{Subject, Trigger, TriggerEvent};

use super::{Ability, AbilityKind, Behavior};

/// The largest N of [`Ability::afflict`]: no printed card's is above 6.
pub const AFFLICT_MOST: u8 = 6;

/// "Whenever this creature becomes blocked" (CR 702.130a).
static AFFLICT_TRIGGER: Trigger = Trigger::BECOMES_BLOCKED;

/// Afflict's effects by N, "defending player loses N life" (CR 702.130a); the entry at 0 is
/// never used.
static AFFLICT: [Effect; AFFLICT_MOST as usize + 1] = {
    let mut effects = [Effect::LoseLife {
        player: Players::DefendingPlayer,
        amount: Amount::Fixed(0),
    }; AFFLICT_MOST as usize + 1];
    let mut n: u8 = 1;
    while n <= AFFLICT_MOST {
        effects[n as usize] = Effect::LoseLife {
            player: Players::DefendingPlayer,
            amount: Amount::Fixed(n),
        };
        n += 1;
    }
    effects
};

/// Melee's "+1/+1 for each opponent you attacked with a creature this combat" (CR 702.121a).
static MELEE_BONUS: [Modification; 1] = [Modification::plus_pt_by(
    &Amount::PlayersAttacked,
    &Amount::PlayersAttacked,
)];

/// Melee's effect: "it gets +1/+1 until end of turn for each opponent you attacked with a
/// creature this combat" (CR 702.121a).
static MELEE_EFFECT: Effect = Effect::Modify {
    objects: Objects::This,
    modifications: &MELEE_BONUS,
    duration: Duration::EndOfTurn,
};

/// Dethrone's trigger: "Whenever this creature attacks the player with the most life or tied
/// for most life" (CR 702.105a).
static DETHRONE_TRIGGER: Trigger = Trigger::ATTACKS.attacking(Players::MostLife);

/// Training's other-attacker filter: "with power greater than this creature's power"
/// (CR 702.149a).
static GREATER_POWER_THAN_THIS: Filter =
    Filter::stat(Stat::Power, Comparison::MoreThan, StatValue::SourcePower);

/// Training's trigger: "Whenever this creature and at least one other creature with power
/// greater than this creature's power attack" (CR 702.149a).
static TRAINING_TRIGGER: Trigger =
    Trigger::attacks_with_other(Subject::This, &GREATER_POWER_THAN_THIS, Players::You);

/// Dethrone's and training's shared effect: "put a +1/+1 counter on this creature"
/// (CR 702.105a, CR 702.149a).
static PLUS_ONE_COUNTER: Effect = Effect::AddCounters {
    objects: Objects::This,
    kind: CounterKind::PlusOne,
    count: Amount::Fixed(1),
};

/// Ingest's effect: "that player exiles the top card of their library" (CR 702.115a).
static INGEST_EFFECT: Effect = Effect::Exile(Objects::LibraryTop {
    players: &Players::ThatPlayer,
    count: &Amount::Fixed(1),
});

/// The largest N of [`Ability::poisonous`]: no printed card's is above 3.
pub const POISONOUS_MOST: u8 = 3;

/// Poisonous's effects by N, "that player gets N poison counters" (CR 702.70a); the entry at
/// 0 is never used.
static POISONOUS: [Effect; POISONOUS_MOST as usize + 1] = {
    let mut effects = [add_player_counters(Players::ThatPlayer, CounterKind::Poison, 0);
        POISONOUS_MOST as usize + 1];
    let mut n: u8 = 1;
    while n <= POISONOUS_MOST {
        effects[n as usize] = add_player_counters(Players::ThatPlayer, CounterKind::Poison, n);
        n += 1;
    }
    effects
};

impl Ability {
    /// Afflict N ([CR 702.130a]): "'Afflict N' means 'Whenever this creature becomes blocked,
    /// defending player loses N life.'" Multiple instances trigger separately ([CR 702.130b]).
    /// Ammit Eternal and Neheb, the Eternal have it.
    ///
    /// # Panics
    ///
    /// If `n` is 0 or above [`AFFLICT_MOST`].
    ///
    /// [CR 702.130a]: https://yawgatog.com/resources/magic-rules/#R702130a
    /// [CR 702.130b]: https://yawgatog.com/resources/magic-rules/#R702130b
    pub const fn afflict(n: u8) -> Ability {
        assert!(n >= 1 && n <= AFFLICT_MOST, "afflict runs from 1 to 6");
        Ability::triggered(&AFFLICT_TRIGGER).effect(&AFFLICT[n as usize])
    }

    /// Melee ([CR 702.121a]): "'Melee' means 'Whenever this creature attacks, it gets +1/+1
    /// until end of turn for each opponent you attacked with a creature this combat.'"
    /// Multiple instances trigger separately ([CR 702.121b]). Deputized Protester, Adriana,
    /// Captain of the Guard and Drogskol Reinforcements have or grant it.
    ///
    /// [CR 702.121a]: https://yawgatog.com/resources/magic-rules/#R702121a
    /// [CR 702.121b]: https://yawgatog.com/resources/magic-rules/#R702121b
    pub const MELEE: Ability = Ability::triggered(&Trigger::ATTACKS).effect(&MELEE_EFFECT);

    /// Dethrone ([CR 702.105a]): "'Dethrone' means 'Whenever this creature attacks the player
    /// with the most life or tied for most life, put a +1/+1 counter on this creature.'"
    /// Multiple instances trigger separately ([CR 702.105b]). Grenzo's Cutthroat and Marchesa's
    /// Emissary have it.
    ///
    /// [CR 702.105a]: https://yawgatog.com/resources/magic-rules/#R702105a
    /// [CR 702.105b]: https://yawgatog.com/resources/magic-rules/#R702105b
    pub const DETHRONE: Ability = Ability::triggered(&DETHRONE_TRIGGER).effect(&PLUS_ONE_COUNTER);

    /// Training ([CR 702.149a]): "'Training' means 'Whenever this creature and at least one
    /// other creature with power greater than this creature's power attack, put a +1/+1 counter
    /// on this creature.'" Multiple instances trigger separately ([CR 702.149b]). Gryff Rider
    /// and Hopeful Initiate have it.
    ///
    /// [CR 702.149a]: https://yawgatog.com/resources/magic-rules/#R702149a
    /// [CR 702.149b]: https://yawgatog.com/resources/magic-rules/#R702149b
    pub const TRAINING: Ability = Ability::triggered(&TRAINING_TRIGGER).effect(&PLUS_ONE_COUNTER);

    /// Ingest ([CR 702.115a]): "'Ingest' means 'Whenever this creature deals combat damage to a
    /// player, that player exiles the top card of their library.'" Multiple instances trigger
    /// separately ([CR 702.115b]). Culling Drone and Mist Intruder have it.
    ///
    /// [CR 702.115a]: https://yawgatog.com/resources/magic-rules/#R702115a
    /// [CR 702.115b]: https://yawgatog.com/resources/magic-rules/#R702115b
    pub const INGEST: Ability =
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&INGEST_EFFECT);

    /// Poisonous N ([CR 702.70a]): "'Poisonous N' means 'Whenever this creature deals combat
    /// damage to a player, that player gets N poison counters.'" Multiple instances trigger
    /// separately ([CR 702.70b]). Virulent Sliver and Snake Cult Initiation grant it.
    ///
    /// # Panics
    ///
    /// If `n` is 0 or above [`POISONOUS_MOST`].
    ///
    /// [CR 702.70a]: https://yawgatog.com/resources/magic-rules/#R70270a
    /// [CR 702.70b]: https://yawgatog.com/resources/magic-rules/#R70270b
    pub const fn poisonous(n: u8) -> Ability {
        assert!(n >= 1 && n <= POISONOUS_MOST, "poisonous runs from 1 to 3");
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&POISONOUS[n as usize])
    }

    /// N, when this is [`Ability::afflict`]: its trigger and its effect are afflict's.
    pub fn afflict_n(&self) -> Option<u8> {
        if !matches!(self.kind(), AbilityKind::Triggered)
            || !self
                .trigger()
                .is_some_and(|trigger| std::ptr::eq(trigger, &raw const AFFLICT_TRIGGER))
        {
            return None;
        }
        let Behavior::Data(effect) = self.body() else {
            return None;
        };
        (1..=AFFLICT_MOST).find(|&n| std::ptr::eq(effect, &raw const AFFLICT[n as usize]))
    }

    /// Whether this is [`Ability::MELEE`]: its trigger and its effect are melee's.
    pub fn is_melee(&self) -> bool {
        matches!(self.kind(), AbilityKind::Triggered)
            && self.trigger().is_some_and(|trigger| {
                trigger.is_this(TriggerEvent::Attacks) && trigger.whose == Players::EachPlayer
            })
            && matches!(self.body(), Behavior::Data(effect)
                if std::ptr::eq(effect, &raw const MELEE_EFFECT))
    }

    /// Whether this is [`Ability::DETHRONE`]: its trigger and its effect are dethrone's.
    pub fn is_dethrone(&self) -> bool {
        matches!(self.kind(), AbilityKind::Triggered)
            && self
                .trigger()
                .is_some_and(|trigger| std::ptr::eq(trigger, &raw const DETHRONE_TRIGGER))
            && matches!(self.body(), Behavior::Data(effect)
                if std::ptr::eq(effect, &raw const PLUS_ONE_COUNTER))
    }

    /// Whether this is [`Ability::TRAINING`]: its trigger and its effect are training's.
    pub fn is_training(&self) -> bool {
        matches!(self.kind(), AbilityKind::Triggered)
            && self
                .trigger()
                .is_some_and(|trigger| std::ptr::eq(trigger, &raw const TRAINING_TRIGGER))
            && matches!(self.body(), Behavior::Data(effect)
                if std::ptr::eq(effect, &raw const PLUS_ONE_COUNTER))
    }

    /// Whether this is [`Ability::INGEST`]: its trigger and its effect are ingest's.
    pub fn is_ingest(&self) -> bool {
        matches!(self.kind(), AbilityKind::Triggered)
            && self.trigger().is_some_and(|trigger| {
                trigger.is_this(Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER.event)
                    && trigger.whose == Players::EachPlayer
            })
            && matches!(self.body(), Behavior::Data(effect)
                if std::ptr::eq(effect, &raw const INGEST_EFFECT))
    }

    /// N, when this is [`Ability::poisonous`]: its trigger and its effect are poisonous's.
    pub fn poisonous_n(&self) -> Option<u8> {
        if !matches!(self.kind(), AbilityKind::Triggered)
            || !self.trigger().is_some_and(|trigger| {
                trigger.is_this(Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER.event)
                    && trigger.whose == Players::EachPlayer
            })
        {
            return None;
        }
        let Behavior::Data(effect) = self.body() else {
            return None;
        };
        (1..=POISONOUS_MOST).find(|&n| std::ptr::eq(effect, &raw const POISONOUS[n as usize]))
    }
}
