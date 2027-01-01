//! Predefined tokens more than one card creates, and the names of the tokens that another
//! card's scenarios or the rules library's name. Such a token's definition stays in the file of
//! the card that creates it.

pub use crate::recruit::{HUMAN_SOLDIER, recruit};
use crate::{Token, TokenBack};
use vellum_card::definition::Shape;
use vellum_card::effect::build::{
    add_counters, create_tapped_tokens, create_tokens, draw, exile, explore, gain_life, land,
    lose_life, permit_cast, scry, search, sequence, target, this, those, top_of_library, you,
};
use vellum_card::phrases::{blocked_by, creature_you_control, crews_with, whenever_attacks};
use vellum_card::{
    Ability, AlsoPays, Amount, Army, BlockedBy, CardDef, CastTerms, Condition, Cost, CostPart,
    CounterKind, CrewPower, Duration, Effect, Filter, Found, Governed, KeywordEffect, Keywords,
    LayerSpec, ManaColor, ManaCost, ManaRestriction, ManaSet, Modification, Objects, Players,
    RuleChange, Subtype, Supertypes, TargetSpec, Trigger, TurnEffect, Types, When, Zone, card,
    card_with_shape,
};

/// A token's name where the effect creating it gives none
/// ([CR 111.4](https://yawgatog.com/resources/magic-rules/#R1114)): "If the spell or ability
/// doesn't specify the name of the token, its name is the same as its subtype(s) plus the word
/// 'Token.'"
pub const ELEMENTAL_TOKEN: &str = "Elemental Token";
pub const HUMAN_KNIGHT_TOKEN: &str = "Human Knight Token";
pub const HUMAN_TOKEN: &str = "Human Token";
pub const INSECT_TOKEN: &str = "Insect Token";
pub const MAP_TOKEN: &str = "Map Token";
pub const ROGUE_TOKEN: &str = "Rogue Token";
pub const SAMURAI_TOKEN: &str = "Samurai Token";
pub const SHARK_TOKEN: &str = "Shark Token";
pub const SPIRIT_TOKEN: &str = "Spirit Token";
pub const WARRIOR_TOKEN: &str = "Warrior Token";

/// The Food token's name: its subtype plus the word "Token"
/// ([CR 111.4](https://yawgatog.com/resources/magic-rules/#R1114)).
pub const FOOD_TOKEN: &str = "Food Token";

/// The predefined Food token
/// ([CR 111.10b](https://yawgatog.com/resources/magic-rules/#R11110b)): "A Food token is a
/// colorless Food artifact token with "{2}, {T}, Sacrifice this token: You gain 3 life.""
pub static FOOD: CardDef = card(
    FOOD_TOKEN,
    &[Token::FoodToken.abilities(&[Ability::activated(Cost::of(
        ManaCost::generic(2),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .effect(&gain_life(you(), 3))])],
);

/// The Clue token's name: its subtype plus the word "Token"
/// ([CR 111.4](https://yawgatog.com/resources/magic-rules/#R1114)).
pub const CLUE_TOKEN: &str = "Clue Token";

/// The predefined Clue token
/// ([CR 111.10f](https://yawgatog.com/resources/magic-rules/#R11110f)): "A Clue token is a
/// colorless Clue artifact token with "{2}, Sacrifice this token: Draw a card.""
pub static CLUE: CardDef = card(
    CLUE_TOKEN,
    &[Token::ClueToken.abilities(&[Ability::activated(Cost::of(
        ManaCost::generic(2),
        &[CostPart::SACRIFICE],
    ))
    .effect(&draw(you(), 1))])],
);

static INVESTIGATE: KeywordEffect = KeywordEffect::Investigate {
    player: Players::You,
    count: 1,
    token: &CLUE,
};

/// "Investigate" ([`KeywordEffect::Investigate`],
/// [CR 701.16a](https://yawgatog.com/resources/magic-rules/#R70116a)): "“Investigate” means
/// “Create a Clue token.”" A card whose Oracle text says "create a Clue token" instead, as
/// Callous Inspector's does, writes `create_tokens(you(), &CLUE, 1)`. It lives here, not in
/// `vellum_card`'s `phrases`, because it names [`CLUE`], which `vellum_card` cannot see.
pub const fn investigate() -> Effect {
    Effect::Keyword(&INVESTIGATE)
}

/// "Investigate X times, where X is ..." and "investigate for each ..."
/// ([`KeywordEffect::InvestigateTimes`]): `token`, the [`CLUE`], that many times, the number
/// read once as the instruction is carried out.
pub const fn investigate_times(times: &'static Amount) -> KeywordEffect {
    KeywordEffect::InvestigateTimes {
        player: Players::You,
        times,
        token: &CLUE,
    }
}

/// The Treasure token's name: its subtype plus the word "Token"
/// ([CR 111.4](https://yawgatog.com/resources/magic-rules/#R1114)).
pub const TREASURE_TOKEN: &str = "Treasure Token";

/// The predefined Treasure token
/// ([CR 111.10a](https://yawgatog.com/resources/magic-rules/#R11110a)): "A Treasure token is a
/// colorless Treasure artifact token with "{T}, Sacrifice this token: Add one mana of any
/// color."" Its ability is a mana ability
/// ([CR 605.1a](https://yawgatog.com/resources/magic-rules/#R6051a)): "it doesn't require a
/// target ..., it could add mana to a player's mana pool when it resolves, it's not a loyalty
/// ability ..., and its cost and effect don't move any card to or from a library."
pub static TREASURE: CardDef = card(
    TREASURE_TOKEN,
    &[Token::TreasureToken.abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]),
        // W, U, B, R and G.
        ManaSet {
            colors: 0b1_1111,
            amount: 1,
        },
    )])],
);

/// The 1/1 white Clown Robot artifact creature token, which sticker sheet 35 creates.
pub static CLOWN_ROBOT: CardDef = Token::ClownRobotToken.card();

/// The 1/1 green Squirrel creature token, which sticker sheet 2 creates.
pub static SQUIRREL: CardDef = Token::SquirrelToken.card();

/// The predefined Map artifact token. Its controller can sacrifice it at sorcery speed
/// to have a creature they control explore.
pub static MAP: CardDef = Token::MapToken
    .abilities(&[Ability::activated(Cost::of(
        ManaCost::generic(1),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .target(&TargetSpec::permanent(creature_you_control()))
    .as_a_sorcery()
    .effect(&explore(target()))])
    .card();

/// The Gold token's name: its subtype plus the word "Token"
/// ([CR 111.4](https://yawgatog.com/resources/magic-rules/#R1114)).
pub const GOLD_TOKEN: &str = "Gold Token";

/// The predefined Gold token
/// ([CR 111.10c](https://yawgatog.com/resources/magic-rules/#R11110c)): "A Gold token is a
/// colorless Gold artifact token with “Sacrifice this token: Add one mana of any color.”" Its
/// ability is a mana ability, as Treasure's is.
pub static GOLD: CardDef = Token::GoldToken
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::SACRIFICE]),
        // W, U, B, R and G.
        ManaSet {
            colors: 0b1_1111,
            amount: 1,
        },
    )])
    .card();

/// What Powerstone mana may pay for: anything but a nonartifact spell.
static ARTIFACT_SPELLS_AND_EVERYTHING_ELSE: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::ARTIFACT),
    from: vellum_card::ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: None,
};

/// The Powerstone token's name: its subtype plus the word "Token"
/// ([CR 111.4](https://yawgatog.com/resources/magic-rules/#R1114)).
pub const POWERSTONE_TOKEN: &str = "Powerstone Token";

/// The predefined Powerstone token
/// ([CR 111.10h](https://yawgatog.com/resources/magic-rules/#R11110h)): "A Powerstone token is a
/// colorless Powerstone artifact token with “{T}: Add {C}. This mana can’t be spent to cast a
/// nonartifact spell.”" Its mana pays for any ability and any cost but a nonartifact spell's
/// ([`AlsoPays::Everything`]).
pub static POWERSTONE: CardDef = Token::PowerstoneToken
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))
        .spent_only(&ARTIFACT_SPELLS_AND_EVERYTHING_ELSE)])
    .card();

/// The predefined Vibranium token
/// ([CR 111.10w](https://yawgatog.com/resources/magic-rules/#R11110w)): "A Vibranium token is a
/// colorless Vibranium artifact token with indestructible and "{T}: Add {C}. This mana can't be
/// spent to cast a nonartifact spell.""
pub static VIBRANIUM: CardDef = Token::VibraniumToken
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))
        .spent_only(&ARTIFACT_SPELLS_AND_EVERYTHING_ELSE)])
    .card();

/// The predefined Heartwood token
/// ([CR 111.10x](https://yawgatog.com/resources/magic-rules/#R11110x)): "A Heartwood token is a
/// red and green Heartwood artifact token with "{T}: Add {R} or {G}.""
pub static HEARTWOOD: CardDef = Token::HeartwoodToken
    .abilities(&[Ability::tap_for_mana(ManaSet {
        // R and G.
        colors: 0b1_1000,
        amount: 1,
    })])
    .card();

/// The Blood token's name: its subtype plus the word "Token"
/// ([CR 111.4](https://yawgatog.com/resources/magic-rules/#R1114)).
pub const BLOOD_TOKEN: &str = "Blood Token";

/// The predefined Blood token
/// ([CR 111.10g](https://yawgatog.com/resources/magic-rules/#R11110g)): "A Blood token is a
/// colorless Blood artifact token with “{1}, {T}, Discard a card, Sacrifice this token: Draw a
/// card.”"
pub static BLOOD: CardDef = Token::BloodToken
    .abilities(&[Ability::activated(Cost::of(
        ManaCost::generic(1),
        &[
            CostPart::TAP,
            CostPart::discard(Filter::Any),
            CostPart::SACRIFICE,
        ],
    ))
    .effect(&draw(you(), 1))])
    .card();

/// The Junk token's name: its subtype plus the word "Token"
/// ([CR 111.4](https://yawgatog.com/resources/magic-rules/#R1114)).
pub const JUNK_TOKEN: &str = "Junk Token";

/// The predefined Junk token
/// ([CR 111.10t](https://yawgatog.com/resources/magic-rules/#R11110t)): "A Junk token is a
/// colorless Junk artifact token with “{T}, Sacrifice this token: Exile the top card of your
/// library. You may play that card this turn. Activate only as a sorcery.”"
pub static JUNK: CardDef = Token::JunkToken
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]))
            .as_a_sorcery()
            .effect(&sequence(&[
                exile(top_of_library(&you(), 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played().worded_this_turn(),
                ),
            ])),
    ])
    .card();

/// The Lander token's name: its subtype plus the word "Token"
/// ([CR 111.4](https://yawgatog.com/resources/magic-rules/#R1114)).
pub const LANDER_TOKEN: &str = "Lander Token";

/// The predefined Lander token
/// ([CR 111.10u](https://yawgatog.com/resources/magic-rules/#R11110u)): "A Lander token is a
/// colorless Lander artifact token with “{2}, {T}, Sacrifice this token: Search your library
/// for a basic land card, put it onto the battlefield tapped, then shuffle.”"
pub static LANDER: CardDef = Token::LanderToken
    .abilities(&[Ability::activated(Cost::of(
        ManaCost::generic(2),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .effect(&search(
        you(),
        Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]),
        Found::OntoBattlefieldTapped,
    ))])
    .card();

/// The Mutagen token's name: its subtype plus the word "Token"
/// ([CR 111.4](https://yawgatog.com/resources/magic-rules/#R1114)).
pub const MUTAGEN_TOKEN: &str = "Mutagen Token";

/// The predefined Mutagen token
/// ([CR 111.10v](https://yawgatog.com/resources/magic-rules/#R11110v)): "A Mutagen token is a
/// colorless Mutagen artifact token with “{1}, {T}, Sacrifice this token: Put a +1/+1 counter
/// on target creature. Activate only as a sorcery.”"
pub static MUTAGEN: CardDef = Token::MutagenToken
    .abilities(&[Ability::activated(Cost::of(
        ManaCost::generic(1),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .target(&TargetSpec::creature())
    .as_a_sorcery()
    .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();

/// The Eldrazi Spawn token created by spells and abilities that give it a mana ability.
pub static ELDRAZI_SPAWN: CardDef = Token::EldraziSpawnToken
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::SACRIFICE]),
        ManaSet::one(ManaColor::Colorless),
    )])
    .card();

/// The 1/1 Eldrazi Scion token that can be sacrificed for colorless mana.
pub static ELDRAZI_SCION: CardDef = Token::EldraziScionToken
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::SACRIFICE]),
        ManaSet::one(ManaColor::Colorless),
    )])
    .card();

/// The 0/0 black Orc Army token created by amass Orcs.
pub static ORC_ARMY: CardDef = Token::OrcArmyToken.card();
/// The 0/0 black Zombie Army token created by amass Zombies.
pub static ZOMBIE_ARMY: CardDef = Token::ZombieArmyToken.card();
/// The 0/0 black Goblin Army token created by amass Goblins.
pub static GOBLIN_ARMY: CardDef = Token::GoblinArmyToken.card();

pub const ORCS: Army = Army::new(Subtype::Orc, &ORC_ARMY);
pub const ZOMBIES: Army = Army::new(Subtype::Zombie, &ZOMBIE_ARMY);
pub const GOBLINS: Army = Army::new(Subtype::Goblin, &GOBLIN_ARMY);

/// The artifacts "you control", counted by the Construct token's ability.
static ARTIFACTS_YOU_CONTROL: Amount = Amount::Count(&Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
});

/// The ability of the 0/0 colorless Construct artifact creature token of Urza's Saga and Urza,
/// Lord High Artificer: "This token gets +1/+1 for each artifact you control." The count is
/// read as the layers apply ([CR 613.4c]), so the token grows and shrinks as artifacts come
/// and go. Each card file starts its own Construct token and adds this ability,
/// because the store's printings of a Construct token differ and only a card file's link to
/// its own token chooses one.
///
/// [CR 613.4c]: https://yawgatog.com/resources/magic-rules/#R6134c
pub const CONSTRUCT_ABILITY: Ability = Ability::static_ability(&CONSTRUCT_LAYER);

static CONSTRUCT_LAYER: LayerSpec = LayerSpec {
    affected: Objects::This,
    condition: None,
    modifications: &[Modification::plus_pt_by(
        &ARTIFACTS_YOU_CONTROL,
        &ARTIFACTS_YOU_CONTROL,
    )],
};

/// The Phyrexian Germ token's name: its subtype plus the word "Token"
/// ([CR 111.4](https://yawgatog.com/resources/magic-rules/#R1114)).
pub const PHYREXIAN_GERM_TOKEN: &str = "Phyrexian Germ Token";

/// The 0/0 black Phyrexian Germ creature token that living weapon creates.
pub static PHYREXIAN_GERM: CardDef = Token::PhyrexianGermToken.card();

/// "When this Equipment enters, create [token], then attach this Equipment to it": the
/// triggered ability living weapon, job select and For Mirrodin! stand for, given the steps that create the
/// token and attach this Equipment to it ([`attach_to_new_token_steps`]). A const fn cannot
/// make a static of its argument, so each token's steps are a static of their own. Batterskull,
/// Nettlecyst and Warrior's Sword have such an ability.
pub const fn attach_to_new_token(steps: &'static Effect) -> Ability {
    Ability::triggered(&vellum_card::Trigger::ENTERS).effect(steps)
}

/// The two steps of [`attach_to_new_token`]: one `token` is created, then this Equipment is
/// attached to it. Two tokens made by an effect such as Doubling Season's get the Equipment on
/// one of them.
pub const fn attach_to_new_token_steps(token: &'static CardDef) -> [Effect; 2] {
    [
        create_tokens(you(), token, 1),
        Effect::Attach {
            objects: this(),
            to: those(),
        },
    ]
}

/// Living weapon ([CR 702.92a](https://yawgatog.com/resources/magic-rules/#R70292a)): "Living
/// weapon is a triggered ability. 'Living weapon' means 'When this Equipment enters, create a 0/0
/// black Phyrexian Germ creature token, then attach this Equipment to it.'" It lives here, not in
/// `vellum_card`'s `phrases`, because it names [`PHYREXIAN_GERM`], which `vellum_card` cannot see.
/// Batterskull, Nettlecyst and Skinwing have it.
pub const fn living_weapon() -> Ability {
    attach_to_new_token(&LIVING_WEAPON)
}

static LIVING_WEAPON_STEPS: [Effect; 2] = attach_to_new_token_steps(&PHYREXIAN_GERM);
static LIVING_WEAPON: Effect = sequence(&LIVING_WEAPON_STEPS);

// Token printings as made by: Warrior's Sword

/// The 1/1 colorless Hero creature token that job select creates. The store has a 3/2 white
/// Hero token with vigilance too, so the line above chooses the printing job select's cards
/// link.
pub static HERO: CardDef = Token::HeroToken.card();

/// The Hero token's name: its subtype plus the word "Token"
/// ([CR 111.4](https://yawgatog.com/resources/magic-rules/#R1114)).
pub const HERO_TOKEN: &str = "Hero Token";

/// Job select ([CR 702.182a](https://yawgatog.com/resources/magic-rules/#R702182a)): "Job select
/// is a triggered ability. 'Job select' means 'When this Equipment enters, create a 1/1
/// colorless Hero creature token, then attach this Equipment to it.'" Warrior's Sword, Black
/// Mage's Rod and Bard's Bow have it.
pub const fn job_select() -> Ability {
    attach_to_new_token(&JOB_SELECT)
}

static JOB_SELECT_STEPS: [Effect; 2] = attach_to_new_token_steps(&HERO);
static JOB_SELECT: Effect = sequence(&JOB_SELECT_STEPS);

/// The 2/2 red Rebel creature token that For Mirrodin! creates.
pub static REBEL: CardDef = Token::RebelToken.card();

/// The Rebel token's name: its subtype plus the word "Token"
/// ([CR 111.4](https://yawgatog.com/resources/magic-rules/#R1114)).
pub const REBEL_TOKEN: &str = "Rebel Token";

/// For Mirrodin! ([CR 702.163a](https://yawgatog.com/resources/magic-rules/#R702163a)): "For
/// Mirrodin! is a triggered ability. 'For Mirrodin!' means 'When this Equipment enters, create a
/// 2/2 red Rebel creature token, then attach this Equipment to it.'" Glimmer Lens, Hexgold
/// Halberd and Barbed Batterfist have it.
pub const fn for_mirrodin() -> Ability {
    attach_to_new_token(&FOR_MIRRODIN)
}

static FOR_MIRRODIN_STEPS: [Effect; 2] = attach_to_new_token_steps(&REBEL);
static FOR_MIRRODIN: Effect = sequence(&FOR_MIRRODIN_STEPS);

/// The Servo token's name: its subtype plus the word "Token"
/// ([CR 111.4](https://yawgatog.com/resources/magic-rules/#R1114)).
pub const SERVO_TOKEN: &str = "Servo Token";

/// The 1/1 colorless Servo artifact creature token that fabricate creates.
pub static SERVO: CardDef = Token::ServoToken.card();

/// The largest N of fabricate: no printed card's is above 3.
pub const FABRICATE_MOST: u8 = 5;

const FABRICATE_ENTRIES: usize = FABRICATE_MOST as usize + 1;

/// Fabricate's instructions, by N.
static FABRICATE_CHOICES: [KeywordEffect; FABRICATE_ENTRIES] = {
    let mut choices = [KeywordEffect::Fabricate {
        count: 0,
        token: &SERVO,
    }; FABRICATE_ENTRIES];
    let mut n = 0;
    while n < FABRICATE_ENTRIES {
        choices[n] = KeywordEffect::Fabricate {
            count: n as u8,
            token: &SERVO,
        };
        n += 1;
    }
    choices
};

/// Fabricate's effects, by N.
static FABRICATE_EFFECTS: [Effect; FABRICATE_ENTRIES] = {
    let mut effects = [Effect::Keyword(&FABRICATE_CHOICES[0]); FABRICATE_ENTRIES];
    let mut n = 0;
    while n < FABRICATE_ENTRIES {
        effects[n] = Effect::Keyword(&FABRICATE_CHOICES[n]);
        n += 1;
    }
    effects
};

/// Fabricate N ([CR 702.123a](https://yawgatog.com/resources/magic-rules/#R702123a)):
/// "Fabricate is a triggered ability. “Fabricate N” means “When this permanent enters, you may
/// put N +1/+1 counters on it. If you don't, create N 1/1 colorless Servo
/// artifact creature tokens.”" It lives here, not in `vellum_card`'s `phrases`, because it names
/// [`SERVO`], which `vellum_card` cannot see. A card with it lists [`SERVO`] among its tokens.
/// N runs from 0 to [`FABRICATE_MOST`]; a larger N fails to build. Marionette Apprentice,
/// Glint-Sleeve Artisan and Angel of Invention have it.
pub const fn fabricate(n: u8) -> Ability {
    assert!(n <= FABRICATE_MOST, "fabricate runs from 0 to 5");
    Ability::triggered(&vellum_card::Trigger::ENTERS).effect(&FABRICATE_EFFECTS[n as usize])
}

/// The Incubator token's name: its subtype plus the word "Token"
/// ([CR 111.4](https://yawgatog.com/resources/magic-rules/#R1114)).
pub const INCUBATOR_TOKEN: &str = "Incubator Token";

/// The predefined Incubator token
/// ([CR 111.10i](https://yawgatog.com/resources/magic-rules/#R11110i)): "An Incubator token is a
/// double-faced token. Its front face is a colorless Incubator artifact with “{2}: Transform
/// this token.” Its back face is a 0/0 colorless Phyrexian artifact creature named Phyrexian
/// Token." Transforming it keeps its counters, which a Phyrexian made by incubating 0 lacks, so
/// it dies as a 0/0.
pub static INCUBATOR: CardDef = card_with_shape(
    INCUBATOR_TOKEN,
    Shape::Transforming,
    &[
        Token::IncubatorToken.abilities(&[Ability::activated(Cost::mana(ManaCost::generic(2)))
            .effect(&Effect::Transform(Objects::This))]),
        TokenBack::IncubatorToken,
    ],
);

/// Incubate ([`KeywordEffect::Incubate`]): "Incubate N" creates an [`INCUBATOR`] with N +1/+1
/// counters on it, as "Incubate 2." (Blighted Burgeoning) or "Incubate X, where X is the number
/// of creatures exiled this way." (Sunfall) say. A const fn cannot make a static of its
/// argument, so the card's definition takes a reference to what this returns:
/// `Effect::Keyword(&incubate(Amount::Fixed(2)))`. It lives here, not in `vellum_card`'s
/// `phrases`, because it names [`INCUBATOR`], which `vellum_card` cannot see.
pub const fn incubate(count: Amount) -> KeywordEffect {
    KeywordEffect::Incubate {
        player: Players::You,
        count,
        token: &INCUBATOR,
    }
}

/// "Create a [Role] token attached to [object]" ([`KeywordEffect::CreateAttached`]), as "Create
/// a Monster Role token attached to it." (Monstrous Rage) or "create a Cursed Role token attached
/// to target creature" (Cursed Courtier, Charmed Clothier) say, and with several objects "for each
/// creature your opponents control, create a Cursed Role token attached to that creature" (Asinine
/// Antics), which creates them all in one event. The card's definition takes a
/// reference to what this returns: `Effect::Keyword(&create_role(&MONSTER_ROLE, target()))`.
pub const fn create_role(role: &'static CardDef, to: Objects) -> KeywordEffect {
    KeywordEffect::CreateAttached {
        player: Players::You,
        token: role,
        to,
    }
}

/// A Role's "Enchant creature": the enchant ability is the target of its spell ability, which a
/// token, never cast, keeps only to say what it may enchant (see CR 303.4f).
const ENCHANT_CREATURE: Ability = Ability::spell().target(&TargetSpec::creature());

/// What a Role's static ability does to the creature it enchants.
const fn enchanted(modifications: &'static [Modification]) -> LayerSpec {
    LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications,
    }
}

/// The Cursed Role token
/// ([CR 111.10j](https://yawgatog.com/resources/magic-rules/#R11110j)): "A Cursed Role token is a
/// colorless Aura Role enchantment token named Cursed with enchant creature and “Enchanted
/// creature has base power and toughness 1/1.”"
pub static CURSED_ROLE: CardDef = Token::Cursed
    .abilities(&[
        ENCHANT_CREATURE,
        Ability::static_ability(&enchanted(&[Modification::SetBasePt(
            &Amount::Fixed(1),
            &Amount::Fixed(1),
        )])),
    ])
    .card();

/// The Monster Role token
/// ([CR 111.10k](https://yawgatog.com/resources/magic-rules/#R11110k)): "A Monster Role token is a
/// colorless Aura Role enchantment token named Monster with enchant creature and “Enchanted
/// creature gets +1/+1 and has trample.”"
pub static MONSTER_ROLE: CardDef = Token::Monster
    .abilities(&[
        ENCHANT_CREATURE,
        Ability::static_ability(&enchanted(&[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ])),
    ])
    .card();

/// The Royal Role token
/// ([CR 111.10m](https://yawgatog.com/resources/magic-rules/#R11110m)): "A Royal Role token is a
/// colorless Aura Role enchantment token named Royal with enchant creature and "Enchanted
/// creature gets +1/+1 and has ward {1}.""
pub static ROYAL_ROLE: CardDef = Token::Royal
    .abilities(&[
        ENCHANT_CREATURE,
        Ability::static_ability(&enchanted(&[
            Modification::ModifyPt(1, 1),
            Modification::grant(0),
        ])),
    ])
    .grants(&[Ability::ward(Cost::mana(ManaCost::generic(1)))])
    .card();

/// The Sorcerer Role token
/// ([CR 111.10n](https://yawgatog.com/resources/magic-rules/#R11110n)): "A Sorcerer Role token is
/// a colorless Aura Role enchantment token named Sorcerer with enchant creature and “Enchanted
/// creature gets +1/+1 and has ‘Whenever this creature attacks, scry 1.’”"
pub static SORCERER_ROLE: CardDef = Token::Sorcerer
    .abilities(&[
        ENCHANT_CREATURE,
        Ability::static_ability(&enchanted(&[
            Modification::ModifyPt(1, 1),
            Modification::grant(0),
        ])),
    ])
    .grants(&[whenever_attacks(&scry(you(), 1))])
    .card();

/// The enchantments "you control", counted by the Virtuous Role's ability.
static ENCHANTMENTS_YOU_CONTROL: Amount = Amount::Count(&Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[
        Filter::Types(Types::ENCHANTMENT),
        Filter::Whose(&Players::You),
    ]),
});

/// The Virtuous Role token
/// ([CR 111.10p](https://yawgatog.com/resources/magic-rules/#R11110p)): "A Virtuous Role token is
/// a colorless Aura Role enchantment token named Virtuous with enchant creature and “Enchanted
/// creature gets +1/+1 for each enchantment you control.”" The Role counts itself.
pub static VIRTUOUS_ROLE: CardDef = Token::Virtuous
    .abilities(&[
        ENCHANT_CREATURE,
        Ability::static_ability(&enchanted(&[Modification::plus_pt_by(
            &ENCHANTMENTS_YOU_CONTROL,
            &ENCHANTMENTS_YOU_CONTROL,
        )])),
    ])
    .card();

/// The Wicked Role token
/// ([CR 111.10q](https://yawgatog.com/resources/magic-rules/#R11110q)): "A Wicked Role token is a
/// colorless Aura Role enchantment token named Wicked with enchant creature, “Enchanted
/// creature gets +1/+1,” and “When this token is put into a graveyard from the battlefield,
/// each opponent loses 1 life.”"
pub static WICKED_ROLE: CardDef = Token::Wicked
    .abilities(&[
        ENCHANT_CREATURE,
        Ability::static_ability(&enchanted(&[Modification::ModifyPt(1, 1)])),
        Ability::triggered(&Trigger::DIES).effect(&lose_life(Players::EachOpponent, 1)),
    ])
    .card();

/// "If its toughness is 3 or less", the Young Hero Role's intervening "if".
static TOUGHNESS_AT_MOST_3: Condition =
    Condition::Is(Objects::This, vellum_card::prelude::toughness_at_most(3));

/// The Young Hero Role token
/// ([CR 111.10r](https://yawgatog.com/resources/magic-rules/#R11110r)): "A Young Hero Role token is
/// a colorless Aura Role enchantment token named Young Hero with enchant creature and “Enchanted
/// creature has ‘Whenever this creature attacks, if its toughness is 3 or less, put a +1/+1
/// counter on it.’”"
pub static YOUNG_HERO_ROLE: CardDef = Token::YoungHero
    .abilities(&[
        ENCHANT_CREATURE,
        Ability::static_ability(&enchanted(&[Modification::grant(0)])),
    ])
    .grants(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&TOUGHNESS_AT_MOST_3)
        .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();

// Token printings as made by: Into the Flood Maw

/// The Fish token's name: its subtype plus the word "Token"
/// ([CR 111.4](https://yawgatog.com/resources/magic-rules/#R1114)).
pub const FISH_TOKEN: &str = "Fish Token";

/// The 1/1 blue Fish creature token "Gift a tapped Fish" gives (see CR 702.174f).
pub static FISH: CardDef = Token::FishToken.card();

// Token printings as made by: Octomancer

/// The Octopus token's name: its subtype plus the word "Token"
/// ([CR 111.4](https://yawgatog.com/resources/magic-rules/#R1114)).
pub const OCTOPUS_TOKEN: &str = "Octopus Token";

/// The 8/8 blue Octopus creature token "Gift an Octopus" gives (see CR 702.174i).
pub static OCTOPUS: CardDef = Token::OctopusToken.card();

/// "Gift a card" ([CR 702.174e]): "the effect is “The chosen player draws a card.”" The
/// effect of [`Ability::gift_enters`] or [`Effect::gift_promised`], as Scrapshooter's and
/// Wear Down's.
///
/// [CR 702.174e]: https://yawgatog.com/resources/magic-rules/#R702174e
pub static GIFT_A_CARD: Effect = draw(Players::GiftRecipient, 1);

/// "Gift a Food" ([CR 702.174d]): "the effect is “The chosen player creates a Food token.”"
/// Crumb and Get It's and Valley Rally's.
///
/// [CR 702.174d]: https://yawgatog.com/resources/magic-rules/#R702174d
pub static GIFT_A_FOOD: Effect = create_tokens(Players::GiftRecipient, &FOOD, 1);

/// "Gift a tapped Fish" ([CR 702.174f]): "the effect is “The chosen player creates a tapped
/// 1/1 blue Fish creature token.”" Into the Flood Maw's and Starforged Sword's.
///
/// [CR 702.174f]: https://yawgatog.com/resources/magic-rules/#R702174f
pub static GIFT_A_TAPPED_FISH: Effect = create_tapped_tokens(Players::GiftRecipient, &FISH, 1);

/// "Gift an extra turn" ([CR 702.174g]): "the effect is “The chosen player takes an extra turn
/// after this one.”" Perch Protection's.
///
/// [CR 702.174g]: https://yawgatog.com/resources/magic-rules/#R702174g
pub static GIFT_AN_EXTRA_TURN: Effect =
    Effect::Turn(TurnEffect::ExtraTurn(Players::GiftRecipient, None));

/// "Gift a Treasure" ([CR 702.174h]): "the effect is “The chosen player creates a Treasure
/// token.”" Blooming Blast's and Bilbo's Gambit's.
///
/// [CR 702.174h]: https://yawgatog.com/resources/magic-rules/#R702174h
pub static GIFT_A_TREASURE: Effect = create_tokens(Players::GiftRecipient, &TREASURE, 1);

/// "Gift an Octopus" ([CR 702.174i]): "the effect is “The chosen player creates an 8/8 blue
/// Octopus creature token.”" Octomancer's.
///
/// [CR 702.174i]: https://yawgatog.com/resources/magic-rules/#R702174i
pub static GIFT_AN_OCTOPUS: Effect = create_tokens(Players::GiftRecipient, &OCTOPUS, 1);

// Token printings as made by: Shark Typhoon

/// The blue Shark creature token with flying that Shark Typhoon creates X/X
/// ([`vellum_card::Effect::CreateSizedTokens`]): its power and toughness are each the X it was
/// created with ([`Ability::sized_by_x`]). Other cards that create an X/X Shark, such as
/// Shark Typhoon's Commander printings, share it.
pub static SHARK: CardDef = Token::SharkToken
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::sized_by_x()])
    .card();

// Token printings as made by: Abzan Monument

/// The X/X white Spirit creature token of Tarkir: Dragonstorm, which endure and Abzan Monument
/// create: its power and toughness are each the X it was created with
/// ([`Ability::sized_by_x`]).
pub static ENDURING_SPIRIT: CardDef = Token::SpiritTokenW
    .abilities(&[Ability::sized_by_x()])
    .card();

/// "[Objects] endures [count]" ([`KeywordEffect::Endure`]), as "it endures 1" (Fortress
/// Kin-Guard) or "it endures X, where X is the number of counters on this creature" (Warden of
/// the Grove) say. A const fn cannot make a static of its argument, so the card's definition
/// takes a reference to what this returns: `Effect::Keyword(&endure(this(), Amount::Fixed(1)))`.
/// It lives here, not in `vellum_card`'s `phrases`, because it names [`ENDURING_SPIRIT`], which
/// `vellum_card` cannot see.
pub const fn endure(objects: Objects, count: Amount) -> KeywordEffect {
    KeywordEffect::Endure {
        objects,
        count,
        token: &ENDURING_SPIRIT,
    }
}

// Token printings as made by: Unyielding Gatekeeper

/// The Detective token's name: its subtype plus the word "Token"
/// ([CR 111.4](https://yawgatog.com/resources/magic-rules/#R1114)).
pub const DETECTIVE_TOKEN: &str = "Detective Token";

/// The 2/2 white and blue Detective creature token that Unyielding Gatekeeper, Inside Source
/// and other Murders at Karlov Manor cards create.
pub static DETECTIVE: CardDef = Token::DetectiveToken.card();

// Token printings as made by: Jadar, Ghoulcaller of Nephalia

/// The 2/2 black Zombie creature token with decayed that Jadar, Ghoulcaller of Nephalia and
/// other Innistrad: Midnight Hunt cards create.
pub static ZOMBIE_DECAYED: CardDef = Token::ZombieToken
    .keywords(Keywords::DECAYED)
    .abilities(&Ability::DECAYED)
    .card();

// Token printings as made by: Jacked Rabbit

/// The Rabbit token's name: its subtype plus the word "Token"
/// ([CR 111.4](https://yawgatog.com/resources/magic-rules/#R1114)).
pub const RABBIT_TOKEN: &str = "Rabbit Token";

/// The 1/1 white Rabbit creature token that Jacked Rabbit and Carrot Cake create.
pub static RABBIT: CardDef = Token::RabbitToken.card();

// Token printings as made by: Foggy Swamp Spirit Keeper

const SPIRITS: Filter = Filter::Subtype(Subtype::Spirit);

/// The 1/1 colorless Spirit creature token of Avatar: The Last Airbender, with "This token can't
/// block or be blocked by non-Spirit creatures."
pub static SPIRIT_AMONG_SPIRITS: CardDef = Token::SpiritTokenC
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::OnlyMatching(&SPIRITS),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksOnly {
                blockers: Objects::This,
                attackers: &SPIRITS,
            },
            when: When::AsUsual,
        })
        .in_paragraph_before(),
    ])
    .card();

// Token printings as made by: Back on Track

/// The Pilot token's name: its subtype plus the word "Token"
/// ([CR 111.4](https://yawgatog.com/resources/magic-rules/#R1114)).
pub const PILOT_TOKEN: &str = "Pilot Token";

/// The 1/1 colorless Pilot creature token of Aetherdrift, with "This token saddles Mounts and crews
/// Vehicles as though its power were 2 greater."
pub static PILOT: CardDef = Token::PilotToken
    .abilities(&[Ability::rule_change(&crews_with(
        Objects::This,
        CrewPower::Plus(2),
    ))])
    .card();

// Token printings as made by: Born to Drive

/// The 1/1 colorless Pilot creature token of Kamigawa: Neon Dynasty, with "This token crews
/// Vehicles as though its power were 2 greater."
pub static CREWING_PILOT: CardDef = Token::PilotToken
    .abilities(&[Ability::rule_change(&crews_with(
        Objects::This,
        CrewPower::PlusToCrew(2),
    ))])
    .card();
