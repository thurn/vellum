//! The mutants that do the same as their card in every game, each with why.

/// The mutants no scenario can tell from their card, because the two definitions do the same
/// thing in every game: the card, the node and the neighbour as the failure names them, and
/// why. An entry a scenario kills fails its card's check too, so the list stays current.
pub const EQUIVALENT: &[(&str, &str, &str, &str)] = &[
    (
        "Cruel Fate",
        "ability 0",
        "drop step 0",
        "the choice and the ordering after the look offer the top five cards to the same player, and no scenario reads what a player was shown",
    ),
    (
        "Cruel Fate",
        "ability 0, step 0",
        "Amount::Fixed(4)",
        "the choice and the ordering after the look offer the top five cards to the same player, and no scenario reads what a player was shown",
    ),
    (
        "Web of Inertia",
        "ability 0, step 1, then",
        "rule players Players::You",
        "a rule against attacking you bars the creatures it names, and reads no `players`",
    ),
    (
        "Rotisserie Elemental",
        "ability 0, step 2, then, step 0",
        "Objects::This",
        "the cards are exiled only if it was sacrificed, and \"this\" is then read as the permanent sacrificed (see CR 608.2h)",
    ),
    (
        "Feint",
        "ability 0, step 2",
        "drop filter part 0",
        "only a creature can be blocking, since a permanent that stops being a creature is removed from combat (see CR 506.4)",
    ),
    (
        "Aloy, Savior of Meridian",
        "ability 0, trigger subject filter",
        "filter part 1 filter types Types(1)",
        "only a creature can attack, so an artifact that attacks is an artifact creature (see CR 508.1a)",
    ),
    (
        "Yes Man, Personal Securitron",
        "ability 2",
        "owner of Objects::This",
        "the object that left is Yes Man itself, and a card keeps its owner in every zone",
    ),
    (
        "Lieutenant Nyota Uhura",
        "ability 0, step 1",
        "Objects::Those",
        "the step before is the exile, so \"those\" cards are the cards exiled this way",
    ),
    (
        "Avenge",
        "ability 0, condition",
        "Players::EachOpponent",
        "you never attack yourself, so a player who attacked you is an opponent",
    ),
    (
        "Summons of Saruman",
        "ability 0, step 2",
        "Objects::Those",
        "the step before is the mill, so \"those\" cards are the cards just milled",
    ),
    (
        "Kasla, the Broken Halo",
        "ability 0, trigger subject",
        "A(Keywords(Keywords(16)))",
        "Kasla's ability functions on the battlefield (see CR 113.6). The spell being cast \
         is always a different object from the permanent with the ability",
    ),
    (
        "Evolving Door",
        "ability 0, step 0, otherwise, otherwise, otherwise, otherwise, otherwise",
        "filter part 0 filter types Types(1)",
        "no card has six colors, so searching for a six-color artifact finds nothing, just as searching for a six-color creature does",
    ),
    (
        "Evolving Door",
        "ability 0, step 0, otherwise, otherwise, otherwise, otherwise, otherwise",
        "Amount::Fixed(2)",
        "no card has six colors, so searching for up to two six-color creature cards finds nothing, just as searching for up to one does",
    ),
    (
        "Evolving Door",
        "ability 0, step 0, otherwise, otherwise, otherwise, otherwise, otherwise",
        "Amount::Fixed(0)",
        "no card has six colors, so searching for a six-color creature card finds nothing, just as searching for up to zero cards does, and the library is shuffled after either",
    ),
    (
        "Stolen Uniform",
        "ability 1, trigger player",
        "Players::EachOpponent",
        "a player loses control of a permanent only when another player gains it, and every other player is an opponent",
    ),
    (
        "Sabotage Strategist",
        "ability 0, trigger player",
        "Players::EachOpponent",
        "the trigger counts only creatures that attack its controller, and a player's creatures attack only that player's opponents (see CR 506.2)",
    ),
    (
        "Gonti, Night Minister",
        "ability 1, step 0",
        "exiling 2",
        "the creature's controller looks at one card, so one is the most they can exile",
    ),
    (
        "The Endstone",
        "ability 1",
        "round down",
        "every format starts a player at 20 or 40 life, so half of the starting life total is a whole number",
    ),
    (
        "Spider-Verse",
        "ability 1, inside, step 1",
        "Objects::This",
        "Spider-Verse is a permanent, so asking about it in place of the copy gives every copy haste. A permanent spell's copy has it either way, and haste changes nothing about an instant or sorcery spell",
    ),
    (
        "Avatar Destiny",
        "ability 2, step 2",
        "under owners",
        "the creature card comes from the library of the player who controls the trigger, and every card in a player's library is one they own",
    ),
    (
        "Parker Luck",
        "ability 0, step 2",
        "Players::EachPlayer",
        "only the two target players reveal cards in this resolution, so the cards every player revealed are the cards those two revealed",
    ),
    (
        "Shelldock Isle",
        "ability 3",
        "Players::EachOpponent",
        "the comparison finds the smallest library over both players. Reading each player's opponent's library instead swaps the two library sizes and keeps the same minimum",
    ),
    (
        "Wolfir Silverheart",
        "ability 0, condition",
        "drop condition 0",
        "Silverheart enters as an unpaired creature under the trigger controller's control. When the trigger resolves, the pair instruction already checks that the source is still an unpaired creature under that player's control",
    ),
    (
        "Wolfir Silverheart",
        "ability 1, condition",
        "drop condition 1",
        "the trigger already requires another creature to enter under Silverheart's controller, and an entering creature is unpaired. When the trigger resolves, the pair instruction checks those facts again for the entering creature",
    ),
    (
        "Wolfir Silverheart",
        "ability 1, condition",
        "condition 1 Objects::This",
        "rechecking Silverheart in place of the entering creature is equivalent to dropping that test. The trigger checks the entering creature's type and controller, it enters unpaired, and the pair instruction checks the entering creature when the trigger resolves",
    ),
    (
        "Wings of Velis Vel",
        "keyword",
        "drop CHANGELING",
        "The card build gives this kindred instant every creature type from its Oracle text. Dropping the display keyword leaves those subtypes intact, so Dragonlord's Servant still reduces its cost.",
    ),
    (
        "Phantasmal Image",
        "granted ability 0",
        "Objects::This",
        "the granted ability triggers when the Image itself becomes the target, so the object it triggered on and the object it is on are the same permanent",
    ),
    (
        "Murk Dwellers",
        "ability 0",
        "Objects::This",
        "the trigger records its source as the unblocked attacker, so both references give the bonus to the same permanent if it is still on the battlefield",
    ),
    (
        "Deeproot Warrior",
        "ability 0",
        "Objects::This",
        "the trigger fires only when Deeproot Warrior itself becomes blocked, so the object it triggered on and the object it is on are the same permanent",
    ),
    (
        "Mindslaver",
        "ability 0",
        "Players::EachPlayer",
        "controlling each player during their next turn adds only control of Mindslaver's activator by that same player, which changes nothing: a player already makes every choice of their own turn",
    ),
    (
        "Bolt Bend",
        "ability 0, rule",
        "rule governed 4",
        "Bolt Bend costs {3}{R}, and a cost reduction only removes generic mana, so reducing it by 4 takes off the same {3} as reducing it by 3",
    ),
    (
        "Invasion of Zendikar",
        "ability 0, step 1",
        "free: false",
        "its back face, Awakened Skyclave, has no mana cost, so casting it by paying its mana cost takes no mana, as casting it without paying does",
    ),
    (
        "Living End",
        "ability 2",
        "drop step 1",
        "Living End is a sorcery, so the creature that the suspend cast trigger gives haste never exists; the rules test a_creature_cast_this_way_has_haste_until_its_controller_loses_control_of_it plays it with a suspended creature",
    ),
    (
        "Living End",
        "ability 2, step 1",
        "condition negated",
        "Living End is a sorcery, so the creature that the suspend cast trigger gives haste never exists; the rules test a_creature_cast_this_way_has_haste_until_its_controller_loses_control_of_it plays it with a suspended creature",
    ),
    (
        "Living End",
        "ability 2, step 1",
        "drop condition 0",
        "The remaining condition requires the spell cast by suspend to be a creature. Living End is a sorcery, and declining to cast it leaves no spell.",
    ),
    (
        "Living End",
        "ability 2, step 1",
        "drop condition 1",
        "Giving the spell haste whenever it is cast cannot affect play. Living End resolves as a sorcery and never becomes a permanent.",
    ),
    (
        "Living End",
        "ability 2, step 1",
        "condition 1 filter types Types(1)",
        "Living End is a sorcery, so neither the artifact test nor the creature test grants it haste.",
    ),
    (
        "Living End",
        "ability 2, step 1, then",
        "0 drop",
        "Living End is a sorcery, so the creature that the suspend cast trigger gives haste never exists; the rules test a_creature_cast_this_way_has_haste_until_its_controller_loses_control_of_it plays it with a suspended creature",
    ),
    (
        "Living End",
        "ability 2, step 1",
        "condition 1 Objects::AttachedTo",
        "Living End is a sorcery spell. It cannot be attached to a creature, so testing what it is attached to also fails the creature test.",
    ),
    (
        "Living End",
        "ability 2, step 1, then",
        "Objects::AttachedTo",
        "Living End is a sorcery. The creature test fails before the haste instruction reads its object.",
    ),
    (
        "Hypergenesis",
        "ability 2",
        "drop step 1",
        "Hypergenesis is a sorcery, so the creature that the suspend cast trigger gives haste never exists; the rules test a_creature_cast_this_way_has_haste_until_its_controller_loses_control_of_it plays it with a suspended creature",
    ),
    (
        "Hypergenesis",
        "ability 2, step 1",
        "condition negated",
        "Hypergenesis is a sorcery, so the creature that the suspend cast trigger gives haste never exists; the rules test a_creature_cast_this_way_has_haste_until_its_controller_loses_control_of_it plays it with a suspended creature",
    ),
    (
        "Hypergenesis",
        "ability 2, step 1",
        "drop condition 0",
        "The remaining condition requires the spell cast by suspend to be a creature. Hypergenesis is a sorcery, and declining to cast it leaves no spell.",
    ),
    (
        "Hypergenesis",
        "ability 2, step 1",
        "drop condition 1",
        "Giving the spell haste whenever it is cast cannot affect play. Hypergenesis resolves as a sorcery and never becomes a permanent.",
    ),
    (
        "Hypergenesis",
        "ability 2, step 1",
        "condition 1 filter types Types(1)",
        "Hypergenesis is a sorcery, so neither the artifact test nor the creature test grants it haste.",
    ),
    (
        "Hypergenesis",
        "ability 2, step 1, then",
        "0 drop",
        "Hypergenesis is a sorcery, so the creature that the suspend cast trigger gives haste never exists; the rules test a_creature_cast_this_way_has_haste_until_its_controller_loses_control_of_it plays it with a suspended creature",
    ),
    (
        "Hypergenesis",
        "ability 2, step 1",
        "condition 1 Objects::AttachedTo",
        "Hypergenesis is a sorcery spell. It cannot be attached to a creature, so testing what it is attached to also fails the creature test.",
    ),
    (
        "Hypergenesis",
        "ability 2, step 1, then",
        "Objects::AttachedTo",
        "Hypergenesis is a sorcery. The creature test fails before the haste instruction reads its object.",
    ),
    (
        "Monstrous Rage",
        "Monster: ability 0, target 0",
        "optional",
        "a Role token is never cast, so its spell ability's target spec only says what it may \
         enchant, and `attach::may_enchant` reads the spec's zone and filter, never whether the \
         target is optional",
    ),
    (
        "Geralf's Messenger",
        "ability 2",
        "tapped true",
        "its own replacement makes it enter tapped, so undying returning it tapped changes nothing",
    ),
    (
        "Undercity",
        "ability 8, step 2",
        "under Players::You",
        "the creature card is put onto the battlefield from its controller's library, so you own it and it enters under your control either way",
    ),
    (
        "Sorin, Vengeful Bloodlord",
        "ability 2",
        "under Players::You",
        "the creature card is put onto the battlefield from its controller's graveyard, so you own it and it enters under your control either way",
    ),
    (
        "Caves of Chaos Adventurer",
        "Undercity: ability 8, step 2",
        "under Players::You",
        "the creature card is put onto the battlefield from its controller's library, so you own it and it enters under your control either way",
    ),
    (
        "Skyclave Apparition",
        "ability 1",
        "Players::ControllerOf",
        "the ability reads only cards still in exile. A card in exile has no controller, so \
         asking for its controller gives its owner regardless of who controlled the permanent \
         before exile (CR 108.4a)",
    ),
    (
        "Emrakul, the Aeons Torn",
        "ability 4",
        "Players::ControllerOf",
        "the shuffle happens while Emrakul is in a graveyard, where it has no controller and \
         \"its controller\" is its owner (CR 108.4); a stolen Emrakul is never in a graveyard \
         under its thief's control, so owner and controller are the same player there",
    ),
    (
        "Alabaster Dragon",
        "ability 0",
        "owner of Objects::TriggeredOnIn(Exile)",
        "\"its owner\" is the same card's owner in whichever zone the card is looked for: where none is found, the rules read the owner of the object the ability triggered on (CR 108.3)",
    ),
    (
        "Living End",
        "ability 3, step 0, inside",
        "Players::EachOther(ThatPlayer)",
        "the step runs once for each player, so the graveyards of the other players, taken over all of those runs, are every graveyard",
    ),
    (
        "Forth Eorlingas!",
        "ability 1, trigger duration",
        "UntilYourNextTurn",
        "between cleanup and the start of your next turn, only other players can attack; \
         your creatures cannot deal combat damage to a player as blockers",
    ),
    (
        "Tamiyo, Inquisitive Student",
        "Tamiyo, Seasoned Scholar: ability 3",
        "lasting UntilYourNextTurn",
        "the -1/-0 is given to a creature that attacks on the opponent's turn, the only turn the trigger lasts, and Tamiyo's controller's next turn begins right after that turn ends, so \"until your next turn\" and \"until end of turn\" end at the same moment",
    ),
    (
        "Ajani, Nacatl Pariah",
        "Ajani, Nacatl Avenger: ability 1, step 1",
        "filter creatures",
        "the reflexive trigger checks only the Cat Warrior creature tokens the preceding instruction creates. The implemented token replacements change only how many are created, so both filters count the same tokens",
    ),
    (
        "Gemstone Caverns",
        "ability 0, step 0",
        "under Players::You",
        "the card is in its owner's opening hand and \"you\" is that owner, so it begins the game under its owner's control either way",
    ),
    (
        "Leyline of Abundance",
        "ability 0",
        "under Players::You",
        "the card is in its owner's opening hand and \"you\" is that owner, so it begins the game under its owner's control either way",
    ),
    (
        "Leyline of the Void",
        "ability 0",
        "under Players::You",
        "the card is in its owner's opening hand and \"you\" is that owner, so it begins the game under its owner's control either way",
    ),
    (
        "Hardened Scales",
        "ability 0, replacement event",
        "Counters { objects: All([Types(Types(4)), Whose(You)]), kind: Some(PlusOne), only_effects: true, by: None, players: None }",
        "no cost or rule of a card in the pool puts +1/+1 counters on a creature: every +1/+1 \
         counter is put by an effect, so limiting the replacement to effects changes nothing",
    ),
    (
        "Mowu, Loyal Companion",
        "ability 0, replacement event",
        "Counters { objects: OneOf(This), kind: Some(PlusOne), only_effects: true, by: None, players: None }",
        "no cost or rule of a card in the pool puts +1/+1 counters on a creature: every +1/+1 \
         counter is put by an effect, so limiting the replacement to effects changes nothing",
    ),
    (
        "Gideon, Ally of Zendikar",
        "ability 0, step 0",
        "3 SetSubtypeWord(SubtypeWord(Human))",
        "a planeswalker has a creature type only while something makes it a creature, and in this \
         pool nothing can give Gideon one before his own ability resolves and sets Human",
    ),
    (
        "Kaito, Bane of Nightmares",
        "ability 1, modification",
        "1 SetSubtypeWord(SubtypeWord(Ninja))",
        "setting his type to creature already drops his Kaito subtype, so adding Ninja and replacing his subtypes with Ninja leave him a Ninja only",
    ),
    (
        "Dovin, Grand Arbiter",
        "ability 3, trigger duration",
        "UntilYourNextTurn",
        "a creature you control deals combat damage to a player only as an attacker, in your own turn (CR 510.1b-d), so the trigger sees nothing between this turn and your next",
    ),
    (
        "Aang's Iceberg",
        "ability 1, cost",
        "part 0 4",
        "waterbend can pay only the three generic mana in this activation cost",
    ),
    (
        "Swift Reconfiguration",
        "ability 2, modification",
        "0 SetSubtypeWord(SubtypeWord(Vehicle))",
        "after the Aura sets the permanent's type to artifact, Vehicle is the only artifact subtype an eligible permanent in this pool can already have",
    ),
    (
        "Swift Reconfiguration",
        "granted ability 0",
        "0 SetTypes(Types(5))",
        "crewing sets a Vehicle's types to artifact creature instead of adding them, and the \
         Aura has already made the permanent an artifact, so the two end with the same types",
    ),
    (
        "Double Major",
        "ability 0",
        "new_targets true",
        "no creature spell in the pool has a target, so a copy of one has nothing for its \
         controller to choose new targets for",
    ),
    (
        "Mister Immortal",
        "ability 0",
        "under Players::You",
        "the card's owner activates the ability from the graveyard or exile, so the ability's \
         controller is also the returning card's owner",
    ),
    (
        "Silversmote Ghoul",
        "ability 0",
        "under Players::You",
        "the card's owner controls its graveyard trigger, so both versions return it under \
         that player's control. In the shared graveyard the card has no owner, so both \
         versions give it to the player whose ability returns it",
    ),
    (
        "Winds of Abandon",
        "ability 0, step 1",
        "Players::EachOpponent",
        "only creatures you don't control are exiled, so you control none of them and search \
         for zero cards, and a search for zero cards does nothing",
    ),
    (
        "Winds of Abandon",
        "ability 1, step 1",
        "Players::EachOpponent",
        "only creatures you don't control are exiled, so you control none of them and search \
         for zero cards, and a search for zero cards does nothing",
    ),
    (
        "Infernal Vessel",
        "ability 0, condition",
        "not Objects::This",
        "the creature that died is the source itself, and both names read it as it last existed on the battlefield",
    ),
    (
        "Scrounging Bandar",
        "ability 1",
        "without the may",
        "moving any number of counters includes moving none, which is all that declining does",
    ),
    (
        "Kenessos, Priest of Thassa",
        "ability 1, step 2",
        "under Players::You",
        "the card comes from the top of its controller's own library, so they own it, and a card in a shared library enters under the control of the player who puts it onto the battlefield",
    ),
    (
        "Infesting Radroach",
        "ability 2, condition",
        "Amount::Fixed(0)",
        "the condition is that the card is still in the graveyard, and once it has left, \
         returning it asks and does nothing",
    ),
];
