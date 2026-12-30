//! Boards for conditional alternative costs, Channel, named spell costs and Revolt.

use vellum_card_names::names::{
    A_LITTLE_CHAT, ACHILLES_DAVENPORT, ADELINE_RESPLENDENT_CATHAR, AERIAL_FORMATION,
    AETHER_SPELLBOMB, BITE_DOWN_ON_CRIME, BLOOD_SERVITOR, BRAINSTORM, BUSHY_BODYGUARD,
    CALCULATED_DISMISSAL, CAMELLIA_THE_SEEDMISER, CAPSIZE, CIRCLING_VULTURES, CONTROL_MAGIC,
    COUNTERSPELL, CRUSH_OF_TENTACLES, CUT_RIBBONS, DEADEYE_RIG_HAULER, DELVER_OF_SECRETS,
    DIRGUR_ISLAND_DRAGON, DISRUPTOR_FLUTE, DOOMED_TRAVELER, EAGLE_VISION, ELDRAZI_OBLIGATOR,
    ELITE_SPELLBINDER, ESCAPE_DETECTION, EXTRACT_A_CONFESSION, EZIO_AUDITORE_DA_FIRENZE,
    FABRICATION_FOUNDRY, FATAL_PUSH, FBLTHP_LOST_ON_THE_RANGE, FEED_THE_CYCLE, FIERY_IMPULSE,
    FORCE_OF_NEGATION, FORENSIC_RESEARCHER, FOREST, GLACIAL_RAY, GOLDEN_EGG, GRIZZLY_BEARS,
    HILL_GIANT, HOOKBLADE_VETERAN, INDUCED_AMNESIA, ISLAND, JACE_VRYNS_PRODIGY, KAYAS_ONSLAUGHT,
    LEONIN_SCIMITAR, LIFE_AND_LIMB, LIGHTNING_BOLT, LONGHORN_SHARPSHOOTER,
    MALCOLM_ALLURING_SCOUNDREL, MARDU_SKULLHUNTER, MEMORY_CRYSTAL, MERFOLK_OF_THE_PEARL_TRIDENT,
    MIND_STONE, MONASTERY_RAID, MOUNTAIN, NECRATOG, NIGHT_CLUBBER, NOCTURNAL_HUNGER,
    ONCE_UPON_A_TIME, ORNITHOPTER, OTAWARA_SOARING_CITY, PATH_OF_PERIL, PLAINS, PROCESSOR_ASSAULT,
    RELIQUARY_TOWER, ROD_OF_RUIN, ROLLING_THUNDER, SKEWER_THE_CRITICS, SKY_SKIFF,
    SLICKSHOT_SHOW_OFF, SNUFF_OUT, SPHERE_OF_RESISTANCE, SPIDER_MAN_WEB_SLINGER, SPINNING_DARKNESS,
    STOCK_UP, STOKE_THE_FLAMES, STRIP_MINE, SWAMP, THORNVAULT_FORAGER, THROUGH_THE_BREACH,
    TRIPLICATE_SPIRITS, ULAMOGS_DESPOILER, UNDERWORLD_BREACH, UNYIELDING_GATEKEEPER,
    WASTESCAPE_BATTLEMAGE, WATCHWOLF, WILL_OF_THE_NAGA, ZOMBIE_SCAVENGERS,
};
use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, Seat, TurnStep};
use vellum_scenario::prelude::advance_to;
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};

use super::shorthand::{FOOD_TOKEN, LANDS, OCTOPUS_TOKEN, SPIRIT_TOKEN, cast_with_option, choose};

/// Both seats can cast an instant. Force of Negation can exile a card only on the other turn.
const fn force(name: &'static str, active: Seat) -> Scenario {
    const CAST: &[Action] = &[Action::cast(P1, BRAINSTORM)];
    Scenario::new(name)
        .at(3, active, TurnStep::PrecombatMain)
        .hand(P0, &[FORCE_OF_NEGATION, COUNTERSPELL])
        .battlefield(P0, &[ISLAND; 3])
        .hand(P1, &[BRAINSTORM])
        .battlefield(P1, &[ISLAND])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(CAST)
}

/// An instant with casualty 1, and a creature that triggers as it dies, a token and a creature
/// too weak to sacrifice for it. The opponent can answer the spell.
const fn casualty(name: &'static str, actions: &'static [Action]) -> Scenario {
    const CREATURES: &[Permanent] = &[
        Permanent::new(DOOMED_TRAVELER),
        Permanent::token(SPIRIT_TOKEN),
        Permanent::new(ORNITHOPTER),
        Permanent::new(ISLAND),
        Permanent::new(ISLAND),
    ];
    Scenario::new(name)
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[A_LITTLE_CHAT])
        .permanents(P0, CREATURES)
        .hand(P1, &[COUNTERSPELL])
        .battlefield(P1, &[GRIZZLY_BEARS, ISLAND, ISLAND])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(actions)
}

/// A creature with blitz, its mana cost and its blitz cost both payable. The opponent can answer
/// the spell.
const fn blitz(name: &'static str, actions: &'static [Action]) -> Scenario {
    Scenario::new(name)
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[NIGHT_CLUBBER])
        .battlefield(P0, &[SWAMP; 3])
        .hand(P1, &[COUNTERSPELL])
        .battlefield(P1, &[HILL_GIANT, ISLAND, ISLAND])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(actions)
}

/// Two spells in hand that may collect evidence 6, a permanent whose ability collects evidence 3,
/// and `graveyard` to collect it from.
const fn evidence(name: &'static str, graveyard: &'static [&'static str]) -> Scenario {
    Scenario::new(name)
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[BITE_DOWN_ON_CRIME, EXTRACT_A_CONFESSION])
        .battlefield(
            P0,
            &[
                FORENSIC_RESEARCHER,
                GRIZZLY_BEARS,
                FOREST,
                FOREST,
                FOREST,
                SWAMP,
                SWAMP,
            ],
        )
        .battlefield(P1, &[HILL_GIANT, ISLAND])
        .graveyard(P0, graveyard)
        .library(P0, LANDS)
        .library(P1, LANDS)
}

/// `returned` is tapped between two untapped creatures, so web-slinging can return only it. The
/// opponent holds the card that makes the Octopus token.
const fn web_slinging(name: &'static str, returned: &'static [Permanent]) -> Scenario {
    Scenario::new(name)
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[SPIDER_MAN_WEB_SLINGER, STOCK_UP])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
        .permanents(P0, returned)
        .hand(P1, &[CRUSH_OF_TENTACLES])
        .battlefield(P1, &[ISLAND, JACE_VRYNS_PRODIGY])
        .library(P0, LANDS)
        .library(P1, LANDS)
}

/// `caster` has an Assassin on the battlefield and two spells with freerunning in hand, one of
/// them with {X} in that cost, and `lands` to cast them with. The other player can answer.
const fn freerunning(
    name: &'static str,
    caster: Seat,
    other: Seat,
    lands: &'static [&'static str],
) -> Scenario {
    const ASSASSIN: &[Permanent] = &[Permanent::new(HOOKBLADE_VETERAN)];
    Scenario::new(name)
        .at(3, caster, TurnStep::PrecombatMain)
        .hand(caster, &[EAGLE_VISION, MONASTERY_RAID])
        .permanents(caster, ASSASSIN)
        .battlefield(caster, lands)
        .hand(other, &[COUNTERSPELL])
        .battlefield(other, &[ISLAND, ISLAND])
        .library(P0, LANDS)
        .library(P1, LANDS)
}

/// `player`'s Assassin deals combat damage, and their second main phase begins.
const fn assassin_connects(player: Seat) -> [Action; 2] {
    [
        choose(player, DecisionKind::Attacker, HOOKBLADE_VETERAN),
        advance_to(3, TurnStep::PostcombatMain),
    ]
}

const YOU_CONNECT: &[Action] = &assassin_connects(P0);
const THEY_CAST_FOR_RAID: &[Action] = &{
    let [attack, main] = assassin_connects(P1);
    [attack, main, Action::cast(P1, MARDU_SKULLHUNTER)]
};
const THEY_CAST_FOR_FREERUNNING: &[Action] = &{
    let [attack, main] = assassin_connects(P1);
    [attack, main, cast_with_option(P1, EAGLE_VISION)]
};

/// The first player's main phase after an Assassin of theirs has dealt the opponent combat damage,
/// with `cards` in hand and `others` beside the Assassin.
const fn after_the_assassin(
    name: &'static str,
    cards: &'static [&'static str],
    others: &'static [&'static str],
) -> Scenario {
    const ATTACK: &[Action] = &[choose(P0, DecisionKind::Attacker, HOOKBLADE_VETERAN)];
    const ASSASSIN: &[Permanent] = &[Permanent::new(HOOKBLADE_VETERAN)];
    // Tapped, so nothing blocks.
    const THEIRS: &[Permanent] = &[
        Permanent::new(ADELINE_RESPLENDENT_CATHAR).tapped(),
        Permanent::new(ISLAND),
    ];
    Scenario::new(name)
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, cards)
        .permanents(P0, ASSASSIN)
        .battlefield(P0, others)
        .hand(P1, &[CRUSH_OF_TENTACLES])
        .permanents(P1, THEIRS)
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(ATTACK)
}

/// A card with disguise in hand, and `lands` to cast it with.
const fn disguise(name: &'static str, lands: &'static [&'static str]) -> Scenario {
    Scenario::new(name)
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[UNYIELDING_GATEKEEPER, STOCK_UP])
        .battlefield(P0, lands)
        .battlefield(P1, &[ISLAND, GRIZZLY_BEARS])
        .library(P0, LANDS)
        .library(P1, LANDS)
}

/// `caster` can cast Nocturnal Hunger, with its gift promised or not, at the other player's
/// creature. The other player can answer with an instant.
const fn gift(name: &'static str, caster: Seat, other: Seat) -> Scenario {
    Scenario::new(name)
        .at(3, caster, TurnStep::PrecombatMain)
        .hand(caster, &[NOCTURNAL_HUNGER, STOCK_UP])
        .battlefield(caster, &[SWAMP, SWAMP, SWAMP, FORENSIC_RESEARCHER])
        .hand(other, &[BRAINSTORM])
        .battlefield(other, &[ISLAND, ISLAND, GRIZZLY_BEARS])
        .library(P0, LANDS)
        .library(P1, LANDS)
}

/// `caster` can cast Dirgur Island Dragon as a creature or as its Omen, Skimming Strike, which
/// taps one of the other player's creatures. The other player can answer with an instant.
const fn omen(name: &'static str, caster: Seat, other: Seat) -> Scenario {
    Scenario::new(name)
        .at(3, caster, TurnStep::PrecombatMain)
        .hand(caster, &[DIRGUR_ISLAND_DRAGON, STOCK_UP])
        .battlefield(caster, &[ISLAND; 6])
        .hand(other, &[BRAINSTORM])
        .battlefield(other, &[ISLAND, ISLAND, GRIZZLY_BEARS, ELITE_SPELLBINDER])
        .library(P0, LANDS)
        .library(P1, LANDS)
}

/// `player` casts Skimming Strike and targets the other player's Grizzly Bears.
const fn skimming_strike(player: Seat) -> [Action; 3] {
    [
        Action::cast_face(player, DIRGUR_ISLAND_DRAGON, FaceIx::BACK),
        Action::answer(player, DecisionKind::TargetCount, Pick::Number { n: 1 }),
        choose(player, DecisionKind::Target, GRIZZLY_BEARS),
    ]
}

const YOUR_OMEN: &[Action] = &skimming_strike(P0);
const THEIR_OMEN: &[Action] = &skimming_strike(P1);
const RESOLVING_OMEN: &[Action] = &{
    let [cast, count, target] = skimming_strike(P0);
    [cast, count, target, Action::Resolve]
};

/// The three legendary creatures reduce Otawara's activation to {U}.
const fn channel(name: &'static str) -> Scenario {
    Scenario::new(name)
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[OTAWARA_SOARING_CITY])
        .battlefield(
            P0,
            &[
                ISLAND,
                ADELINE_RESPLENDENT_CATHAR,
                JACE_VRYNS_PRODIGY,
                MALCOLM_ALLURING_SCOUNDREL,
            ],
        )
        .battlefield(P1, &[ELITE_SPELLBINDER, ISLAND])
        .hand(P1, &[BRAINSTORM])
        .library(P0, LANDS)
        .library(P1, LANDS)
}

const fn flute(name: &'static str) -> Scenario {
    Scenario::new(name)
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[DISRUPTOR_FLUTE])
        .battlefield(P0, &[ISLAND; 2])
        .hand(P1, &[BRAINSTORM])
        .battlefield(P1, &[ISLAND; 4])
        .library(P0, LANDS)
        .library(P1, LANDS)
}

/// The first player has two Foods and four cards in their graveyard, so they can forage either
/// way. The opponent's graveyard holds a card that makes a Food token.
const fn foraging(name: &'static str) -> Scenario {
    const FOODS: &[Permanent] = &[Permanent::token(FOOD_TOKEN), Permanent::new(GOLDEN_EGG)];
    Scenario::new(name)
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, FOODS)
        .graveyard(P0, &[BRAINSTORM, PLAINS, ELITE_SPELLBINDER, STOCK_UP])
        .battlefield(P1, &[GRIZZLY_BEARS, ISLAND])
        .graveyard(P1, &[NOCTURNAL_HUNGER])
        .library(P0, LANDS)
        .library(P1, LANDS)
}

/// Bushy Bodyguard's trigger offers to forage.
const fn may_forage(name: &'static str) -> Scenario {
    const TRIGGER: &[Action] = &[
        Action::cast(P0, BUSHY_BODYGUARD),
        Action::Resolve,
        Action::Resolve,
    ];
    foraging(name)
        .hand(P0, &[BUSHY_BODYGUARD, STOCK_UP])
        .battlefield(P0, &[FOREST, FOREST])
        .actions(TRIGGER)
}

/// Both casters have an instant and a sorcery in their graveyards. Paying for
/// Fiery Impulse saves it from the counter, but the other player still scries
/// before the three damage kills Hill Giant.
const fn spell_mastery(name: &'static str) -> Scenario {
    Scenario::new(name)
        .at(4, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[MOUNTAIN; 4])
        .hand(P0, &[FIERY_IMPULSE, MOUNTAIN])
        .graveyard(P0, &[LIGHTNING_BOLT, SKEWER_THE_CRITICS])
        .library(P0, LANDS)
        .battlefield(P1, &[HILL_GIANT, GRIZZLY_BEARS, ISLAND, ISLAND, ISLAND])
        .hand(P1, &[CALCULATED_DISMISSAL])
        .graveyard(P1, &[COUNTERSPELL, STOCK_UP])
        .library(P1, &[BRAINSTORM, FOREST, ISLAND, PLAINS])
}

pub(super) const COSTS: &[Scenario] = &[
    // Respond to Ornithopter by targeting the stolen Bears and a token. Both Islands
    // must pay for blue, so Submit stays disabled until four of the five cards are picked.
    Scenario::new("graveyard-delve-targets")
        .at(3, P1, TurnStep::PrecombatMain)
        .hand(P0, &[WILL_OF_THE_NAGA])
        .battlefield(P0, &[GRIZZLY_BEARS, ISLAND, ISLAND])
        .graveyard(P0, &[PLAINS, SWAMP, MOUNTAIN, FOREST, STOCK_UP])
        .hand(P1, &[CONTROL_MAGIC, ORNITHOPTER, TRIPLICATE_SPIRITS])
        .battlefield(P1, &[ISLAND; 4])
        .permanents(P1, &[Permanent::token(SPIRIT_TOKEN)])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P1, CONTROL_MAGIC),
            choose(P1, DecisionKind::Target, GRIZZLY_BEARS),
            Action::Resolve,
            Action::cast(P1, ORNITHOPTER),
            Action::cast(P0, WILL_OF_THE_NAGA),
        ]),
    // The token and Watchwolf pay both white symbols. The borrowed Bears, transformed
    // Delver and newly animated Forest leave one Island for Auto Pay. No source pays red.
    Scenario::new("pay-convoke")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[CONTROL_MAGIC, TRIPLICATE_SPIRITS, STOKE_THE_FLAMES])
        .battlefield(P0, &[ISLAND; 5])
        .permanents(
            P0,
            &[
                Permanent::new(LIFE_AND_LIMB),
                Permanent::new(FOREST).sick(),
                Permanent::token(SPIRIT_TOKEN).sick(),
                Permanent::new(WATCHWOLF),
                Permanent::new(DELVER_OF_SECRETS).transformed(),
            ],
        )
        .battlefield(P1, &[GRIZZLY_BEARS, ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, CONTROL_MAGIC),
            choose(P0, DecisionKind::Target, GRIZZLY_BEARS),
            Action::Resolve,
            Action::cast(P0, TRIPLICATE_SPIRITS),
        ]),
    spell_mastery("spell-mastery-target").actions(&[Action::cast(P0, FIERY_IMPULSE)]),
    spell_mastery("spell-mastery").actions(&[
        Action::cast(P0, FIERY_IMPULSE),
        choose(P0, DecisionKind::Target, HILL_GIANT),
        Action::cast(P1, CALCULATED_DISMISSAL),
    ]),
    Scenario::new("divide-damage-player")
        .hand(P0, &[ROLLING_THUNDER])
        .battlefield(P0, &[MOUNTAIN; 5])
        .battlefield(P1, &[ADELINE_RESPLENDENT_CATHAR])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, ROLLING_THUNDER),
            Action::answer(P0, DecisionKind::X, Pick::Number { n: 3 }),
            Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 2 }),
            choose(P0, DecisionKind::Target, ADELINE_RESPLENDENT_CATHAR),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
        ]),
    // A Blood that Arterial Alchemy makes Equipment: pressing it offers its draw and its equip.
    Scenario::new("blood-abilities")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &["Island"])
        .battlefield(
            P0,
            &[
                "Arterial Alchemy",
                "Mountain",
                "Mountain",
                "Mountain",
                "Grizzly Bears",
            ],
        )
        .permanents(P0, &[Permanent::token("Blood Token")])
        .library(P0, LANDS)
        .library(P1, LANDS),
    web_slinging(
        "web-slinging",
        &[
            Permanent::new(ADELINE_RESPLENDENT_CATHAR),
            Permanent::new(GRIZZLY_BEARS).tapped(),
            Permanent::new(ELITE_SPELLBINDER),
        ],
    ),
    web_slinging(
        "web-slinging-token",
        &[
            Permanent::new(ADELINE_RESPLENDENT_CATHAR),
            Permanent::token(OCTOPUS_TOKEN).tapped(),
            Permanent::new(ELITE_SPELLBINDER),
        ],
    ),
    // The creature that Control Magic took goes to the opponent's hand.
    Scenario::new("web-slinging-stolen")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[SPIDER_MAN_WEB_SLINGER, CONTROL_MAGIC])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, PLAINS])
        .permanents(P1, &[Permanent::new(GRIZZLY_BEARS).tapped()])
        .hand(P1, &[STOCK_UP])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, CONTROL_MAGIC),
            choose(P0, DecisionKind::Target, GRIZZLY_BEARS),
            Action::Resolve,
        ]),
    freerunning(
        "freerunning",
        P0,
        P1,
        &[ISLAND, ISLAND, MOUNTAIN, MOUNTAIN, MOUNTAIN],
    )
    .actions(YOU_CONNECT),
    // Eagle Vision costs {4}{U}, so only its freerunning cost can be paid.
    freerunning("freerunning-alone", P0, P1, &[ISLAND, ISLAND]).actions(YOU_CONNECT),
    // The same Assassin has not attacked, so Eagle Vision can't be cast with these lands, and
    // Monastery Raid only for its mana cost.
    freerunning("freerunning-unmet", P0, P1, &[ISLAND, ISLAND, MOUNTAIN]),
    freerunning("freerunning-stack-opponent", P1, P0, &[ISLAND, ISLAND])
        .actions(THEY_CAST_FOR_FREERUNNING),
    after_the_assassin("raid-bounce", &[DEADEYE_RIG_HAULER], &[ISLAND; 4]),
    // The defender can respond to the raid trigger, then chooses a card from their own hand.
    Scenario::new("raid-discard")
        .at(3, P1, TurnStep::PrecombatMain)
        .hand(P1, &[MARDU_SKULLHUNTER])
        .battlefield(P1, &[HOOKBLADE_VETERAN, SWAMP, SWAMP])
        .hand(P0, &[FOREST, GRIZZLY_BEARS, BRAINSTORM])
        .battlefield(P0, &[ISLAND])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(THEY_CAST_FOR_RAID),
    // The opponent lost life to the first spell, so the second can be cast for its spectacle cost
    // or its mana cost.
    Scenario::new("spectacle-chooser")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[LIGHTNING_BOLT, SKEWER_THE_CRITICS])
        .battlefield(P0, &[MOUNTAIN; 4])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, LIGHTNING_BOLT),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
            Action::Resolve,
        ]),
    // The cost is an action: a blue creature goes back to the hand.
    after_the_assassin(
        "freerunning-return",
        &[ESCAPE_DETECTION, STOCK_UP],
        &[
            GRIZZLY_BEARS,
            JACE_VRYNS_PRODIGY,
            MERFOLK_OF_THE_PEARL_TRIDENT,
            PLAINS,
        ],
    ),
    // Freerunning {U}{B} is printed and {B}{B} is given, and the mana cost can be paid too.
    after_the_assassin(
        "freerunning-given",
        &[ACHILLES_DAVENPORT, STOCK_UP],
        &[EZIO_AUDITORE_DA_FIRENZE, ISLAND, SWAMP, SWAMP, SWAMP],
    ),
    Scenario::new("evidence-payment")
        .battlefield(P0, &[FORENSIC_RESEARCHER, ISLAND])
        .battlefield(P1, &[ADELINE_RESPLENDENT_CATHAR, ISLAND])
        .graveyard(P0, &[BRAINSTORM, COUNTERSPELL, STOCK_UP])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[Action::activate(P0, FORENSIC_RESEARCHER, 1)]),
    // Three artifacts whose mana values are 1, 2 and 4 beside one of 0: 3 takes the first two.
    Scenario::new("exact-total-exile")
        .battlefield(
            P0,
            &[
                FABRICATION_FOUNDRY,
                LEONIN_SCIMITAR,
                SKY_SKIFF,
                ROD_OF_RUIN,
                ORNITHOPTER,
                PLAINS,
                PLAINS,
                PLAINS,
            ],
        )
        .battlefield(P1, &[ADELINE_RESPLENDENT_CATHAR, ISLAND])
        .graveyard(P0, &[MIND_STONE, AETHER_SPELLBOMB])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::activate(P0, FABRICATION_FOUNDRY, 1),
            Action::answer(P0, DecisionKind::X, Pick::Number { n: 3 }),
            choose(P0, DecisionKind::Target, MIND_STONE),
        ]),
    // Three cards the opponent owns in exile can pay, and one of the caster's own can't.
    Scenario::new("process-payment")
        .hand(P0, &[PROCESSOR_ASSAULT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[HILL_GIANT, ADELINE_RESPLENDENT_CATHAR])
        .exile(P0, &[ROD_OF_RUIN])
        .exile(P1, &[BRAINSTORM, COUNTERSPELL, STOCK_UP])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, PROCESSOR_ASSAULT),
            choose(P0, DecisionKind::Target, HILL_GIANT),
        ]),
    // Ulamog's Despoiler takes two of the three cards the opponent owns in exile as it enters.
    Scenario::new("process-two")
        .hand(P0, &[ULAMOGS_DESPOILER])
        .battlefield(P0, &[MOUNTAIN; 6])
        .battlefield(P1, &[HILL_GIANT])
        .exile(P0, &[ROD_OF_RUIN])
        .exile(P1, &[BRAINSTORM, COUNTERSPELL, STOCK_UP])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, ULAMOGS_DESPOILER),
            Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
        ]),
    // Induced Amnesia exiles the opponent's hand face down, a pile the caster may not look at,
    // beside one card that lies face up.
    Scenario::new("process-pile")
        .hand(P0, &[INDUCED_AMNESIA, PROCESSOR_ASSAULT])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[GRIZZLY_BEARS, STOCK_UP])
        .battlefield(P1, &[HILL_GIANT, ADELINE_RESPLENDENT_CATHAR])
        .exile(P1, &[COUNTERSPELL])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, INDUCED_AMNESIA),
            Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
            Action::cast(P0, PROCESSOR_ASSAULT),
            choose(P0, DecisionKind::Target, HILL_GIANT),
        ]),
    // Each of two opponents owns two of the exiled cards that can pay.
    Scenario::new("process-owners")
        .seats(3)
        .hand(P0, &[PROCESSOR_ASSAULT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[HILL_GIANT])
        .battlefield(P2, &[ADELINE_RESPLENDENT_CATHAR])
        .exile(P1, &[BRAINSTORM, COUNTERSPELL])
        .exile(P2, &[STOCK_UP, ROD_OF_RUIN])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .library(P2, LANDS)
        .actions(&[
            Action::cast(P0, PROCESSOR_ASSAULT),
            choose(P0, DecisionKind::Target, HILL_GIANT),
        ]),
    // Bite Down on Crime costs {2} less with evidence collected, and the graveyard comes to 8.
    evidence("evidence-chooser", &[STOCK_UP, HILL_GIANT, BRAINSTORM]),
    // A graveyard of lands comes to 0, so neither the cards in hand nor the Researcher's second
    // ability can collect evidence.
    evidence("evidence-short", &[ISLAND, SWAMP, FOREST]),
    Scenario::new("strive-payment")
        .hand(P0, &[AERIAL_FORMATION])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, FORENSIC_RESEARCHER])
        .battlefield(P1, &[ADELINE_RESPLENDENT_CATHAR])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, AERIAL_FORMATION),
            Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 2 }),
            choose(P0, DecisionKind::Target, FORENSIC_RESEARCHER),
            choose(P0, DecisionKind::Target, ADELINE_RESPLENDENT_CATHAR),
        ]),
    force("ways-force-of-negation", P1),
    force("ways-force-of-negation-own-turn", P0),
    force("pitch-force-of-negation", P1).hand(P0, &[FORCE_OF_NEGATION, COUNTERSPELL, STOCK_UP]),
    Scenario::new("ways-once-upon-a-time")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[ONCE_UPON_A_TIME])
        .battlefield(P0, &[FOREST; 2])
        .library(P0, LANDS)
        .library(P1, LANDS),
    Scenario::new("ways-snuff-out")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[SNUFF_OUT])
        .battlefield(P0, &[SWAMP; 4])
        .battlefield(P1, &[ELITE_SPELLBINDER])
        .library(P0, LANDS)
        .library(P1, LANDS),
    channel("ways-channel-reduced"),
    channel("channel-reduced-theirs").actions(&[
        Action::activate(P0, OTAWARA_SOARING_CITY, 1),
        choose(P0, DecisionKind::Target, ELITE_SPELLBINDER),
    ]),
    flute("choice-disruptor-flute").actions(&[Action::cast(P0, DISRUPTOR_FLUTE)]),
    flute("named-spell-cost").actions(&[
        Action::cast(P0, DISRUPTOR_FLUTE),
        choose(P0, DecisionKind::ChooseObject, BRAINSTORM),
    ]),
    // Either creature can pay for emerge. Eight lands also leave the ordinary cast open.
    Scenario::new("ways-emerge")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[vellum_card_names::names::TWISTED_RIDDLEKEEPER])
        .battlefield(
            P0,
            &[
                STRIP_MINE,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                GRIZZLY_BEARS,
                HILL_GIANT,
            ],
        )
        .library(P0, LANDS)
        .library(P1, LANDS),
    Scenario::new("ways-dual-kicker")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[WASTESCAPE_BATTLEMAGE])
        .battlefield(P0, &[STRIP_MINE, STRIP_MINE, STRIP_MINE, FOREST, ISLAND])
        .battlefield(
            P1,
            &[ELITE_SPELLBINDER, JACE_VRYNS_PRODIGY, DISRUPTOR_FLUTE],
        )
        .library(P0, LANDS)
        .library(P1, LANDS),
    // Both triggers have one legal target. The other player can respond to the spell.
    Scenario::new("dual-kicker-stack")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[WASTESCAPE_BATTLEMAGE])
        .battlefield(P0, &[STRIP_MINE, STRIP_MINE, STRIP_MINE, FOREST, ISLAND])
        .battlefield(P1, &[GRIZZLY_BEARS, DISRUPTOR_FLUTE, ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::Cast {
                player: P0,
                card: WASTESCAPE_BATTLEMAGE,
                face: FaceIx::FRONT,
                costs: Castings::only(0).with(1),
            },
            Action::order_trigger(P0, WASTESCAPE_BATTLEMAGE, 1),
        ]),
    gift("gift-chooser", P0, P1),
    gift("gift-promised-stack-opponent", P1, P0).actions(&[
        cast_with_option(P1, NOCTURNAL_HUNGER),
        choose(P1, DecisionKind::Target, GRIZZLY_BEARS),
    ]),
    gift("gift-declined-stack", P0, P1).actions(&[
        Action::cast(P0, NOCTURNAL_HUNGER),
        choose(P0, DecisionKind::Target, GRIZZLY_BEARS),
    ]),
    // The opponent passes, so the Food is made and then the creature is destroyed.
    gift("gift-promised-resolves", P0, P1).actions(&[
        cast_with_option(P0, NOCTURNAL_HUNGER),
        choose(P0, DecisionKind::Target, GRIZZLY_BEARS),
        Action::Resolve,
    ]),
    // An automatic payment would reveal the creature on the first click.
    Scenario::new("manifest-turn-up")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(GRIZZLY_BEARS).manifested()])
        .battlefield(P0, &[FOREST; 2])
        .library(P0, LANDS)
        .library(P1, LANDS),
    disguise("disguise-chooser", &[PLAINS; 3]),
    // The face-down cast can't be paid for, and the choice shows it all the same.
    disguise("disguise-chooser-face-up-alone", &[PLAINS; 2]),
    omen("omen-chooser", P0, P1),
    omen("omen-on-stack", P0, P1).actions(YOUR_OMEN),
    omen("omen-on-stack-opponent", P1, P0).actions(THEIR_OMEN),
    // The opponent passes, so the Omen resolves and its card is shuffled into the library.
    omen("omen-resolves", P0, P1).actions(RESOLVING_OMEN),
    Scenario::new("casting-aftermath-hand")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[CUT_RIBBONS])
        .battlefield(P0, &[MOUNTAIN; 2])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, LANDS)
        .library(P1, LANDS),
    Scenario::new("casting-aftermath")
        .at(3, P0, TurnStep::PrecombatMain)
        .graveyard(P0, &[CUT_RIBBONS, ISLAND, ISLAND, ISLAND])
        .battlefield(P0, &[MOUNTAIN, SWAMP, SWAMP, SWAMP, UNDERWORLD_BREACH])
        .battlefield(P1, &[ELITE_SPELLBINDER])
        .library(P0, LANDS)
        .library(P1, LANDS),
    casualty("casualty-chooser", &[]),
    casualty("casualty-sacrifice", &[cast_with_option(P0, A_LITTLE_CHAT)]),
    casualty(
        "casualty-trigger-order",
        &[
            cast_with_option(P0, A_LITTLE_CHAT),
            choose(P0, DecisionKind::ChooseObject, DOOMED_TRAVELER),
        ],
    ),
    casualty(
        "casualty-on-stack",
        &[
            cast_with_option(P0, A_LITTLE_CHAT),
            choose(P0, DecisionKind::ChooseObject, SPIRIT_TOKEN),
        ],
    ),
    casualty("casualty-declined", &[Action::cast(P0, A_LITTLE_CHAT)]),
    blitz("blitz-chooser", &[]),
    blitz("blitz-cast", &[cast_with_option(P0, NIGHT_CLUBBER)]),
    blitz("blitz-declined", &[Action::cast(P0, NIGHT_CLUBBER)]),
    Scenario::new("cleave-chooser")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[PATH_OF_PERIL])
        .battlefield(P0, &[PLAINS, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[ELITE_SPELLBINDER, GRIZZLY_BEARS])
        .library(P0, LANDS)
        .library(P1, LANDS),
    Scenario::new("blood-discard-cost")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[BLOOD_SERVITOR, ISLAND, HILL_GIANT])
        .battlefield(P0, &[SWAMP; 4])
        .battlefield(P1, &[ELITE_SPELLBINDER])
        .library(P0, LANDS)
        .library(P1, LANDS)
        // The Servitor resolves, and then its trigger makes the token.
        .actions(&[
            Action::cast(P0, BLOOD_SERVITOR),
            Action::Resolve,
            Action::Resolve,
            advance_to(3, TurnStep::PostcombatMain),
        ]),
    Scenario::new("casting-buyback")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[CAPSIZE])
        .battlefield(P0, &[ISLAND; 6])
        .battlefield(P1, &[ELITE_SPELLBINDER])
        .library(P0, LANDS)
        .library(P1, LANDS),
    Scenario::new("casting-buyback-reduced")
        .hand(P0, &[CAPSIZE])
        .battlefield(
            P0,
            &[MEMORY_CRYSTAL, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .battlefield(P1, &[SPHERE_OF_RESISTANCE, ISLAND])
        .library(P0, LANDS)
        .library(P1, LANDS),
    Scenario::new("casting-spinning-darkness-cost")
        .hand(P0, &[SPINNING_DARKNESS])
        .graveyard(
            P0,
            &[NECRATOG, ISLAND, ZOMBIE_SCAVENGERS, CIRCLING_VULTURES],
        )
        .battlefield(P0, &[SWAMP; 6])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, LANDS)
        .library(P1, LANDS),
    Scenario::new("casting-plot")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[SLICKSHOT_SHOW_OFF])
        .battlefield(P0, &[MOUNTAIN; 2])
        .library(P0, LANDS)
        .library(P1, LANDS),
    // The top card of the library has a plot ability of its own beside the one an effect gives it.
    Scenario::new("casting-plot-from-library")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[HILL_GIANT])
        .battlefield(
            P0,
            &[
                FBLTHP_LOST_ON_THE_RANGE,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .library(P0, &[LONGHORN_SHARPSHOOTER, ISLAND, ISLAND, ISLAND])
        .library(P1, LANDS),
    Scenario::new("casting-foretell")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[KAYAS_ONSLAUGHT])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, HILL_GIANT])
        .library(P0, LANDS)
        .library(P1, LANDS),
    // A full hand beside a card plotted on an earlier turn, which can be cast, and one plotted
    // this turn, which can't.
    Scenario::new("plotted-cards")
        .at(1, P0, TurnStep::PrecombatMain)
        .hand(
            P0,
            &[
                SLICKSHOT_SHOW_OFF,
                SLICKSHOT_SHOW_OFF,
                STOCK_UP,
                BRAINSTORM,
                COUNTERSPELL,
                FATAL_PUSH,
                CAPSIZE,
                SNUFF_OUT,
                HILL_GIANT,
                GRIZZLY_BEARS,
            ],
        )
        .battlefield(P0, &[RELIQUARY_TOWER, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[ELITE_SPELLBINDER])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::activate(P0, SLICKSHOT_SHOW_OFF, 1),
            advance_to(3, TurnStep::PrecombatMain),
            Action::activate(P0, SLICKSHOT_SHOW_OFF, 1),
        ]),
    Scenario::new("casting-splice")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[GLACIAL_RAY, THROUGH_THE_BREACH])
        .battlefield(P0, &[MOUNTAIN; 8])
        .battlefield(P1, &[ELITE_SPELLBINDER])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, GLACIAL_RAY)]),
    Scenario::new("choice-may-pay")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[ELDRAZI_OBLIGATOR])
        .battlefield(
            P0,
            &[MOUNTAIN, STRIP_MINE, STRIP_MINE, STRIP_MINE, STRIP_MINE],
        )
        .permanents(P1, &[Permanent::new(ELITE_SPELLBINDER).tapped()])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, ELDRAZI_OBLIGATOR)]),
    Scenario::new("revolt-fatal-push")
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[FATAL_PUSH])
        .battlefield(P0, &[SWAMP, STRIP_MINE])
        .hand(P1, &[BRAINSTORM])
        .battlefield(P1, &[ELITE_SPELLBINDER, JACE_VRYNS_PRODIGY, ISLAND, PLAINS])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::activate(P0, STRIP_MINE, 1),
            choose(P0, DecisionKind::Target, PLAINS),
            Action::cast(P0, FATAL_PUSH),
            choose(P0, DecisionKind::Target, ELITE_SPELLBINDER),
        ]),
    may_forage("forage-either"),
    may_forage("forage-graveyard"),
    foraging("forage-cost")
        .battlefield(P0, &[CAMELLIA_THE_SEEDMISER, SWAMP, SWAMP])
        .actions(&[Action::activate(P0, CAMELLIA_THE_SEEDMISER, 2)]),
    // The Hill Giant takes the two lands and both mana of the ability that forages.
    foraging("forage-mana")
        .hand(P0, &[HILL_GIANT])
        .battlefield(P0, &[THORNVAULT_FORAGER, FOREST, FOREST])
        .actions(&[Action::cast(P0, HILL_GIANT)]),
    foraging("forage-or-pay")
        .hand(P0, &[FEED_THE_CYCLE, STOCK_UP])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .actions(&[
            Action::cast(P0, FEED_THE_CYCLE),
            choose(P0, DecisionKind::Target, GRIZZLY_BEARS),
        ]),
];
