//! The rules of the designations a player can have, as card definitions that no deck holds
//! ([`Shape::Designation`]). A card that can give a player one lists its
//! definition among what it creates ([`CardDef::creating`]), as a card lists its emblem, so a
//! game's table holds the designation's abilities. The inherent ability of speed is kept the same
//! way ([`Shape::Inherent`]), and so is that of rad counters.

use crate::definition::Shape;
use crate::effect::build::{
    become_monarch, carried_object, creature, delay_with, discard, draw, lose_life,
    may_cast_copy_free, nonland, permanents, sacrifice, sequence, take_initiative,
    venture_into_undercity, you,
};
use crate::{
    Ability, Amount, Behavior, BlockedBy, CardDef, Comparison, Condition, CounterEffect,
    CounterKind, Dealing, DealtTo, Effect, Face, Filter, LayerSpec, Modification, Objects,
    PlayerDesignation, Players, Subject, Supertypes, Trigger, TriggerEvent, TurnStep, Types, card,
    card_with_shape,
};

/// The monarch's two abilities
/// ([CR 726.2](https://yawgatog.com/resources/magic-rules/#R7262)): "The full texts of these
/// abilities are “At the beginning of the monarch’s end step, that player draws a card” and
/// “Whenever a creature deals combat damage to the monarch, its controller becomes the
/// monarch.”" They have no source and are controlled by the monarch, so "you" is the monarch.
pub static THE_MONARCH: CardDef = card_with_shape(
    "The Monarch",
    Shape::Designation(PlayerDesignation::Monarch),
    &[Face::EMPTY.abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&draw(you(), 1)),
        Ability::triggered(
            &Trigger::deals_damage(Subject::A(creature()), Dealing::Combat, DealtTo::Player)
                .whose(Players::You),
        )
        .effect(&become_monarch(Players::ControllerOf(Objects::TriggeredOn))),
    ])],
);

/// The initiative's three abilities
/// ([CR 727.2](https://yawgatog.com/resources/magic-rules/#R7272)): "The full text of these
/// abilities are “At the beginning of the upkeep of the player who has the initiative, that
/// player ventures into Undercity,” “Whenever one or more creatures a player controls deal
/// combat damage to the player who has the initiative, the controller of those creatures
/// takes the initiative,” and “Whenever a player takes the initiative, that player ventures
/// into Undercity.”" They have no source and are controlled by the player who has the
/// initiative, so "you" is that player.
pub static THE_INITIATIVE: CardDef = card_with_shape(
    "The Initiative",
    Shape::Designation(PlayerDesignation::Initiative),
    &[Face::EMPTY.abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&venture_into_undercity(you())),
        Ability::triggered(&Trigger::combat_damage_batch(creature(), Players::You))
            .effect(&take_initiative(Players::ThatPlayer)),
        Ability::triggered(&Trigger::takes(
            PlayerDesignation::Initiative,
            Players::EachPlayer,
        ))
        .effect(&venture_into_undercity(Players::ThatPlayer)),
    ])],
);

/// The designation a player receives from ascend ([CR 702.131c]):
/// "The city's blessing is a designation that has no rules meaning other than to act as a
/// marker that other rules and effects can identify."
///
/// [CR 702.131c]: https://yawgatog.com/resources/magic-rules/#R702131c
pub static CITYS_BLESSING: CardDef = card_with_shape(
    "The City's Blessing",
    Shape::Designation(PlayerDesignation::CitysBlessing),
    &[Face::EMPTY],
);

/// The designation a player receives from storied ([CR 702.195b]):
/// "Enduring story is a designation that has no rules meaning other than to act as a marker
/// that other rules and effects can identify."
///
/// [CR 702.195b]: https://yawgatog.com/resources/magic-rules/#R702195b
pub static ENDURING_STORY: CardDef = card_with_shape(
    "Enduring Story",
    Shape::Designation(PlayerDesignation::EnduringStory),
    &[Face::EMPTY],
);

/// Below 4: "if your speed is less than 4".
static SPEED_BELOW_MAX: Condition = Condition::Compare(
    Amount::Speed(Players::You),
    Comparison::LessThan,
    Amount::Fixed(4),
);

/// The inherent triggered ability of a player with speed ([CR 702.179d]): "There is an
/// inherent triggered ability associated with a player having 1 or more speed. This ability
/// has no source and is controlled by that player. That ability is “Whenever one or more
/// opponents lose life during your turn, if your speed is less than 4, your speed increases
/// by 1. This ability triggers only once each turn.”" No event of the game matches its
/// trigger: the rules of speed make it trigger as an opponent loses life (`vellum_rules`'
/// `game::speed`), so "you" is the player whose speed it raises. A game's table adds it by
/// itself when one of its cards gives a player speed (`vellum_kernel`'s `Capability::Speed`).
///
/// [CR 702.179d]: https://yawgatog.com/resources/magic-rules/#R702179d
pub static SPEED: CardDef = card_with_shape(
    "Speed",
    Shape::Inherent,
    &[
        Face::EMPTY.abilities(&[Ability::triggered(&Trigger::REFLEXIVE)
            .only_if(&SPEED_BELOW_MAX)
            .effect(&Effect::ChangeSpeed {
                player: Players::You,
                by: 1,
            })]),
    ],
);

/// "The number of rad counters they have".
const RAD_COUNTERS: Amount = Amount::PlayerCounters(Players::ThatPlayer, CounterKind::Rad);

/// "If that player has one or more rad counters".
static HAS_RAD: Condition = Condition::Compare(RAD_COUNTERS, Comparison::AtLeast, Amount::Fixed(1));

/// "Each nonland card milled this way".
const NONLAND_MILLED: Amount = Amount::Count(&Objects::Matching(&Objects::Milled, nonland()));

/// The inherent triggered ability of rad counters ([CR 729.1]): "This ability has no source and
/// is controlled by the active player. This is an exception to rule 113.8. The full text of this
/// ability is “At the beginning of each player’s precombat main phase, if that player has one or
/// more rad counters, that player mills a number of cards equal to the number of rad counters
/// they have. For each nonland card milled this way, that player loses 1 life and removes one
/// rad counter from themselves.”" It names the player whose phase began, not "you", since another
/// player may control a copy of it. The rules match it once, as the active player's
/// (`vellum_rules`' `game::radiation`). A game's table adds it by itself when one of its cards
/// gives rad counters (`vellum_kernel`'s `Capability::Radiation`).
///
/// [CR 729.1]: https://yawgatog.com/resources/magic-rules/#R7291
pub static RADIATION: CardDef = card_with_shape(
    "Radiation",
    Shape::Inherent,
    &[Face::EMPTY.abilities(&[Ability::triggered(&Trigger::step(
        TurnStep::PrecombatMain,
        Players::EachPlayer,
    ))
    .only_if(&HAS_RAD)
    .effect(&sequence(&[
        Effect::Mill {
            player: Players::ThatPlayer,
            count: RAD_COUNTERS,
        },
        Effect::LoseLife {
            player: Players::ThatPlayer,
            amount: NONLAND_MILLED,
        },
        Effect::Counters(CounterEffect::RemovePlayerCounters {
            player: Players::ThatPlayer,
            kind: Some(CounterKind::Rad),
            count: NONLAND_MILLED,
            up_to: false,
        }),
    ]))])],
);

/// The two triggered abilities of suspend that work in exile ([CR 702.62a]), which a card there
/// has once an effect gives it suspend ([`crate::KeywordEffect::GainSuspend`]). The rules match
/// them for each such card as the abilities of that card (`vellum_rules`' trigger matching), so
/// "this card" is the exiled card and "you" is its owner. A game's table adds this definition by
/// itself when one of its cards gives suspend (`vellum_kernel`'s `Capability::GivesSuspend`).
///
/// [CR 702.62a]: https://yawgatog.com/resources/magic-rules/#R70262a
pub static SUSPEND: CardDef = card_with_shape(
    "Suspend",
    Shape::Inherent,
    &[Face::EMPTY.abilities(&[crate::SUSPEND_UPKEEP, crate::SUSPEND_CAST])],
);

/// "You may copy the encoded card and you may cast the copy without paying its mana cost." The card
/// is what granted the ability.
static CAST_ENCODED: Effect = may_cast_copy_free(you(), Objects::Granter);

/// The triggered ability that a creature has for each card encoded on it ([CR 702.99a]): "For as
/// long as this card is encoded on that creature, that creature has ‘Whenever this creature deals
/// combat damage to a player, you may copy the encoded card and you may cast the copy without paying
/// its mana cost.’" It is among the face's granted abilities, since the exiled card grants it. Layer 6
/// grants it once for each such card (`vellum_rules`' `continuous::layers`): the creature is its source,
/// that creature's controller is "you", and the exiled card is what granted it
/// ([`Objects::Granter`]). A game's table adds this definition by itself when one of its cards has
/// cipher (`vellum_kernel`'s `Capability::HasCipher`).
///
/// [CR 702.99a]: https://yawgatog.com/resources/magic-rules/#R70299a
pub static CIPHER: CardDef = card_with_shape(
    "Cipher",
    Shape::Inherent,
    &[Face::EMPTY.grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&CAST_ENCODED),
    ])],
);

/// Whether `ability` is the one of [`CIPHER`], which offers to cast a copy of an encoded card.
pub fn casts_encoded(ability: &Ability) -> bool {
    matches!(ability.body(), Behavior::Data(effect) if std::ptr::eq(effect, &raw const CAST_ENCODED))
}

/// "Copy the exiled card. You may cast the copy without paying its mana cost."
static CAST_EXILED_COPY: Effect = may_cast_copy_free(you(), Objects::Granter);

/// The triggered ability granted to a creature when a card is exiled linked to it
/// ([`crate::KeywordEffect::ExileAndGrantCombatCast`]): "Whenever this creature deals combat
/// damage to a player, copy the exiled card. You may cast the copy without paying its mana cost."
/// Layer 6 grants it once for each exiled card linked to that creature, with the exiled card as
/// [`Objects::Granter`].
pub static EXILED_COMBAT_CAST: CardDef = card_with_shape(
    "Exiled Combat Cast",
    Shape::Inherent,
    &[Face::EMPTY.grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&CAST_EXILED_COPY),
    ])],
);

/// The emblem's name (see CR 701.54c).
pub const RING_NAME: &str = "The Ring";

/// "Your Ring-bearer": the creature its holder chose as the Ring last tempted them (see
/// CR 701.54e).
const RING_BEARER: Filter = Filter::RingBearer(&Players::You);

/// "Your Ring-bearer is legendary".
const LEGENDARY: Ability = Ability::static_ability(&LayerSpec {
    affected: permanents(RING_BEARER),
    condition: None,
    modifications: &[Modification::AddSupertypes(Supertypes::LEGENDARY)],
});

/// "... and can't be blocked by creatures with greater power."
const EVASIVE: Ability = Ability::rule_change(&crate::phrases::blocked_by(
    permanents(RING_BEARER),
    BlockedBy::GreaterPower,
));

/// "Whenever your Ring-bearer attacks, draw a card, then discard a card."
const LOOTS: Ability =
    Ability::triggered(&Trigger::of(TriggerEvent::Attacks, Subject::A(RING_BEARER)))
        .effect(&sequence(&[draw(you(), 1), discard(you(), 1)]));

/// "Whenever your Ring-bearer becomes blocked by a creature, that creature's controller
/// sacrifices it at end of combat." Its delayed ability is [`SACRIFICES`], the fifth of the
/// emblem's abilities.
const BLOCKED: Ability = Ability::triggered(&Trigger::of(
    TriggerEvent::BecomesBlocked {
        by: Some(&Filter::Types(Types::CREATURE)),
    },
    Subject::A(RING_BEARER),
))
.effect(&delay_with(4, Objects::TriggeredOn));

/// [`BLOCKED`]'s delayed ability: "... sacrifices it at end of combat."
const SACRIFICES: Ability =
    Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
        .effect(&sacrifice(carried_object()));

/// "Whenever your Ring-bearer deals combat damage to a player, each opponent loses 3 life."
const DRAINS: Ability = Ability::triggered(&Trigger::deals_damage(
    Subject::A(RING_BEARER),
    Dealing::Combat,
    DealtTo::Player,
))
.effect(&lose_life(Players::EachOpponent, 3));

/// The emblem named The Ring, one definition for each number of times the Ring has tempted
/// its holder, up to four ([CR 701.54c]): "As long as the Ring has tempted that player two or
/// more times, it has “Whenever your Ring-bearer attacks, draw a card, then discard a card.”"
/// and so on for three and four times. Level `n` (at index `n - 1`) has the first `n` of
/// its abilities, so a player's emblem says how often the Ring has tempted them. A card
/// that makes the Ring tempt lists all four among what it creates ([`RING_LEVELS`]).
///
/// [CR 701.54c]: https://yawgatog.com/resources/magic-rules/#R70154c
pub static THE_RING: [CardDef; 4] = [
    card(
        RING_NAME,
        &[Face::EMPTY.abilities(RING_ABILITIES.split_at(2).0)],
    ),
    card(
        RING_NAME,
        &[Face::EMPTY.abilities(RING_ABILITIES.split_at(3).0)],
    ),
    card(
        RING_NAME,
        &[Face::EMPTY.abilities(RING_ABILITIES.split_at(5).0)],
    ),
    card(RING_NAME, &[Face::EMPTY.abilities(&RING_ABILITIES)]),
];

/// Every ability the Ring's emblem can have, in the order it gains them. Each level's
/// definition has the first of them, so every level shares one copy of each ability.
static RING_ABILITIES: [Ability; 6] = [LEGENDARY, EVASIVE, LOOTS, BLOCKED, SACRIFICES, DRAINS];

/// The four definitions of [`THE_RING`], for [`CardDef::creating`] on a card that makes the
/// Ring tempt a player: "When this creature enters, the Ring tempts you."
pub static RING_LEVELS: [&CardDef; 4] = [&THE_RING[0], &THE_RING[1], &THE_RING[2], &THE_RING[3]];
