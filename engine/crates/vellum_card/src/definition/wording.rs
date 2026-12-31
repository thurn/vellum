//! The marks that word an ability's text as its card does, where Oracle text words one
//! definition in two ways by the age of the card. No game reads any of them.

use super::{Face, FaceAbility};
use crate::index::GrantIx;

/// How Oracle text joins an instruction to the one before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Join {
    /// "Draw a card. Scry 1."
    Stop,
    /// "Draw a card, then scry 1."
    Then,
    /// "Draw a card and lose 1 life."
    And,
    /// "Draw a card. Then scry 1."
    StopThen,
    /// "Put a +1/+1 counter on this creature and a +1/+1 counter on target creature": "and",
    /// with the verb said once. Also a subject said once: "gets +3/+3 until end of turn
    /// and must be blocked", or "enters with a counter on it and gains hexproof".
    AndShared,
}

/// The word Oracle text uses for an object that the ability has named. The text writes the
/// possessive ("its", "that creature's") where the sentence needs one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reference {
    /// The card's name, or "this creature" as the card calls itself.
    Name,
    /// "It".
    It,
    /// "That creature".
    That(ReferenceNoun),
    /// "The token".
    The(ReferenceNoun),
}

/// What [`Reference::That`] and [`Reference::The`] call an object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferenceNoun {
    Card,
    Spell,
    Permanent,
    Token,
    Creature,
    Artifact,
    Enchantment,
    Land,
    Planeswalker,
    Equipment,
    Aura,
    Vehicle,
}

impl ReferenceNoun {
    pub const ALL: [ReferenceNoun; 12] = [
        ReferenceNoun::Card,
        ReferenceNoun::Spell,
        ReferenceNoun::Permanent,
        ReferenceNoun::Token,
        ReferenceNoun::Creature,
        ReferenceNoun::Artifact,
        ReferenceNoun::Enchantment,
        ReferenceNoun::Land,
        ReferenceNoun::Planeswalker,
        ReferenceNoun::Equipment,
        ReferenceNoun::Aura,
        ReferenceNoun::Vehicle,
    ];

    /// The noun as Oracle text writes it, a subtype with a capital.
    pub const fn name(self) -> &'static str {
        match self {
            ReferenceNoun::Card => "card",
            ReferenceNoun::Spell => "spell",
            ReferenceNoun::Permanent => "permanent",
            ReferenceNoun::Token => "token",
            ReferenceNoun::Creature => "creature",
            ReferenceNoun::Artifact => "artifact",
            ReferenceNoun::Enchantment => "enchantment",
            ReferenceNoun::Land => "land",
            ReferenceNoun::Planeswalker => "planeswalker",
            ReferenceNoun::Equipment => "Equipment",
            ReferenceNoun::Aura => "Aura",
            ReferenceNoun::Vehicle => "Vehicle",
        }
    }
}

/// How one ability's card words it ([`Face::wordings`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(
    clippy::struct_excessive_bools,
    reason = "each mark is a choice of words that a card makes apart from the others"
)]
pub struct Wording {
    /// The ability, one the face has or one it grants.
    pub ability: FaceAbility,
    names_you: bool,
    not_yours: bool,
    duration_first: bool,
    short_name: bool,
    this_aura: bool,
    if_you_pay: bool,
    if_destroyed: bool,
    offer_first: bool,
    keywords_follow: bool,
    second_target: bool,
    chooses_color: bool,
    each_controller: bool,
    shuffle_apart: bool,
    owner_shuffles: bool,
    that_player_controls: bool,
    additional_time: bool,
    additional_card: bool,
    that_spell: bool,
    condition_last: bool,
    says_colorless: bool,
    player_of_choice: bool,
    assembles_twice: bool,
    each: bool,
    a_counter: bool,
    number_of: bool,
    among: bool,
    your_hand: bool,
    double_all: bool,
    puts_onto: bool,
    one_or_more: bool,
    and_spells: bool,
    time_last: bool,
    others_together: bool,
    target_first: bool,
    losses_last: bool,
    you_spend: bool,
    yours_attack: bool,
    you_at: &'static [u8],
    joins: &'static [Join],
    references: &'static [(u8, Reference)],
}

impl Wording {
    /// The wording of the `ability`th of the face's abilities, counting from 0, with no mark.
    pub const fn of(ability: u8) -> Wording {
        Wording::of_ability(FaceAbility::own(ability))
    }

    /// The wording of the `grant`th ability in [`Face::grants`], counting from 0, with no
    /// mark.
    pub const fn of_grant(grant: u8) -> Wording {
        Wording::of_ability(FaceAbility::Grant(GrantIx::new(grant)))
    }

    const fn of_ability(ability: FaceAbility) -> Wording {
        Wording {
            ability,
            names_you: false,
            not_yours: false,
            duration_first: false,
            short_name: false,
            this_aura: false,
            if_you_pay: false,
            if_destroyed: false,
            offer_first: false,
            keywords_follow: false,
            second_target: false,
            chooses_color: false,
            each_controller: false,
            shuffle_apart: false,
            owner_shuffles: false,
            that_player_controls: false,
            additional_time: false,
            additional_card: false,
            that_spell: false,
            condition_last: false,
            says_colorless: false,
            player_of_choice: false,
            assembles_twice: false,
            each: false,
            a_counter: false,
            number_of: false,
            among: false,
            your_hand: false,
            double_all: false,
            puts_onto: false,
            one_or_more: false,
            and_spells: false,
            time_last: false,
            others_together: false,
            target_first: false,
            losses_last: false,
            you_spend: false,
            yours_attack: false,
            you_at: &[],
            joins: &[],
            references: &[],
        }
    }

    /// "Each opponent sacrifices a creature with the greatest power among creatures that
    /// player controls", where another card says "they control".
    #[must_use]
    pub const fn says_that_player_controls(self) -> Wording {
        Wording {
            that_player_controls: true,
            ..self
        }
    }

    /// Whether the text says "that player controls"
    /// ([`Wording::says_that_player_controls`]).
    pub const fn names_that_player(&self) -> bool {
        self.that_player_controls
    }

    /// The text copies a spell "an additional time", as the second of two such abilities does.
    #[must_use]
    pub const fn says_additional_time(self) -> Wording {
        Wording {
            additional_time: true,
            ..self
        }
    }

    /// Whether the text says "an additional time" ([`Wording::says_additional_time`]).
    pub const fn copies_additional_time(&self) -> bool {
        self.additional_time
    }

    /// "Draw a card, then draw an additional card for each ...", where another card says
    /// "then draw a card for each ...".
    #[must_use]
    pub const fn says_additional_card(self) -> Wording {
        Wording {
            additional_card: true,
            ..self
        }
    }

    /// Whether the text calls a later draw "additional" ([`Wording::says_additional_card`]).
    pub const fn draws_additional_cards(&self) -> bool {
        self.additional_card
    }

    /// "Copy that spell", where another card says "copy it" of the spell just cast.
    #[must_use]
    pub const fn says_that_spell(self) -> Wording {
        Wording {
            that_spell: true,
            ..self
        }
    }

    /// Whether the text says "that spell" ([`Wording::says_that_spell`]).
    pub const fn names_that_spell(&self) -> bool {
        self.that_spell
    }

    /// "Prevent all damage that would be dealt this turn if {W} was spent to cast this spell",
    /// where another card says the condition first.
    #[must_use]
    pub const fn says_condition_last(self) -> Wording {
        Wording {
            condition_last: true,
            ..self
        }
    }

    /// Whether the text says a condition on the mana spent after its instruction
    /// ([`Wording::says_condition_last`]).
    pub const fn puts_condition_last(&self) -> bool {
        self.condition_last
    }

    /// The face's [`crate::Keywords::DEVOID`] is written "[name] is colorless." and not
    /// "Devoid", as on a card older than the keyword. Either is the same
    /// characteristic-defining ability
    /// ([CR 604.3](https://yawgatog.com/resources/magic-rules/#R6043)): "Some static abilities
    /// are characteristic-defining abilities. A characteristic-defining ability conveys
    /// information about an object's characteristics that would normally be found elsewhere on
    /// that object". Ghostfire.
    #[must_use]
    pub const fn says_it_is_colorless(self) -> Wording {
        Wording {
            says_colorless: true,
            ..self
        }
    }

    /// Whether the text says "[name] is colorless." ([`Wording::says_it_is_colorless`]).
    pub const fn names_colorlessness(&self) -> bool {
        self.says_colorless
    }

    /// "{T}: A player of your choice adds {C}.", where another card says "Choose a player. That
    /// player adds {C}." Victory Chimes.
    #[must_use]
    pub const fn says_player_of_your_choice(self) -> Wording {
        Wording {
            player_of_choice: true,
            ..self
        }
    }

    /// Whether the text says "a player of your choice" ([`Wording::says_player_of_your_choice`]).
    pub const fn names_player_of_your_choice(&self) -> bool {
        self.player_of_choice
    }

    /// The text ends "If a Rigger you control would assemble a Contraption, it assembles two
    /// Contraptions instead." Assemble is a keyword action of the Unstable set's silver-bordered
    /// cards, none of which can be in a game here, so the replacement never has an event to
    /// replace and no game runs anything for it. Steamflogger Boss.
    #[must_use]
    pub const fn says_riggers_assemble_twice(self) -> Wording {
        Wording {
            assembles_twice: true,
            ..self
        }
    }

    /// Whether the text ends with the Contraption replacement
    /// ([`Wording::says_riggers_assemble_twice`]).
    pub const fn names_contraptions(&self) -> bool {
        self.assembles_twice
    }

    /// This ability refers to its source by the first word of its name.
    #[must_use]
    pub const fn short_name(self) -> Wording {
        Wording {
            short_name: true,
            ..self
        }
    }

    pub const fn uses_short_name(self) -> bool {
        self.short_name
    }

    /// "This Aura", of a permanent that an ability of its own makes an Aura, where another card
    /// still says "this enchantment". The ability that does it says so only from there on.
    #[must_use]
    pub const fn says_this_aura(self) -> Wording {
        Wording {
            this_aura: true,
            ..self
        }
    }

    pub const fn names_this_aura(self) -> bool {
        self.this_aura
    }

    /// The text asks "if you pay" after offering a payment, where it usually asks "if you do".
    #[must_use]
    pub const fn says_if_you_pay(self) -> Wording {
        Wording {
            if_you_pay: true,
            ..self
        }
    }

    /// Whether the text asks "if you pay" ([`Wording::says_if_you_pay`]).
    pub const fn asks_if_you_pay(&self) -> bool {
        self.if_you_pay
    }

    /// The text asks "if a creature is destroyed this way" after destroying its target, where
    /// it usually asks "if you do".
    #[must_use]
    pub const fn says_if_destroyed(self) -> Wording {
        Wording {
            if_destroyed: true,
            ..self
        }
    }

    /// Whether the text asks "if ... is destroyed this way" ([`Wording::says_if_destroyed`]).
    pub const fn asks_if_destroyed(&self) -> bool {
        self.if_destroyed
    }

    /// "Any player may pay {1}. If no one does, ...", where another card says "... unless any
    /// player pays {1}."
    #[must_use]
    pub const fn says_offer_first(self) -> Wording {
        Wording {
            offer_first: true,
            ..self
        }
    }

    /// Whether the text offers the payment first ([`Wording::says_offer_first`]).
    pub const fn offers_first(&self) -> bool {
        self.offer_first
    }

    /// The face's keyword line is printed after this ability's paragraph, not above the
    /// abilities, as a creature's "Indestructible" after its cast trigger is.
    #[must_use]
    pub const fn before_keywords(self) -> Wording {
        Wording {
            keywords_follow: true,
            ..self
        }
    }

    /// Whether the keyword line follows this ability ([`Wording::before_keywords`]).
    pub const fn keywords_follow(&self) -> bool {
        self.keywords_follow
    }

    /// The text calls a target that must differ from an earlier one "a second target", where it
    /// usually says "another target", as Daghatar the Adamant does.
    #[must_use]
    pub const fn says_second_target(self) -> Wording {
        Wording {
            second_target: true,
            ..self
        }
    }

    /// Whether the text says "a second target" ([`Wording::says_second_target`]).
    pub const fn calls_it_second(&self) -> bool {
        self.second_target
    }

    /// "Choose a color. Add one mana of that color for each charge counter on this artifact",
    /// where another card says "Add X mana of any one color, where X is ...".
    #[must_use]
    pub const fn chooses_the_color(self) -> Wording {
        Wording {
            chooses_color: true,
            ..self
        }
    }

    pub const fn asks_to_choose_the_color(&self) -> bool {
        self.chooses_color
    }

    /// "Those creatures don't untap during their controllers' next untap steps", where another
    /// card says "their controller's next untap step".
    #[must_use]
    pub const fn says_each_controller(self) -> Wording {
        Wording {
            each_controller: true,
            ..self
        }
    }

    pub const fn names_each_controller(&self) -> bool {
        self.each_controller
    }

    /// A split search that says "reveal those cards, and put ..." and then "Shuffle" as an
    /// instruction of its own, which the next one can join: "Shuffle, then scry 1."
    #[must_use]
    pub const fn says_shuffle_apart(self) -> Wording {
        Wording {
            shuffle_apart: true,
            ..self
        }
    }

    pub const fn shuffles_apart(&self) -> bool {
        self.shuffle_apart
    }

    /// "Choose target artifact or enchantment. Its owner shuffles it into their library.",
    /// where another card says "Shuffle target permanent into its owner's library".
    #[must_use]
    pub const fn says_owner_shuffles(self) -> Wording {
        Wording {
            owner_shuffles: true,
            ..self
        }
    }

    pub const fn names_owner_shuffling(&self) -> bool {
        self.owner_shuffles
    }

    /// The text speaks of a group one member at a time: "each creature you control with a
    /// counter on it gains flying", "target creature cards each with mana value 3 or less".
    #[must_use]
    pub const fn says_each(self) -> Wording {
        Wording { each: true, ..self }
    }

    /// Whether the card records [`Wording::says_each`].
    pub const fn names_each(&self) -> bool {
        self.each
    }

    /// "If one or more cards left your graveyard this turn", where another card says "if a
    /// card left your graveyard this turn". Also "spells that target one or more commanders you
    /// control", where another says "that target a creature you control".
    #[must_use]
    pub const fn says_one_or_more(self) -> Wording {
        Wording {
            one_or_more: true,
            ..self
        }
    }

    /// Whether the card records [`Wording::says_one_or_more`].
    #[must_use]
    pub const fn names_one_or_more(&self) -> bool {
        self.one_or_more
    }

    /// "Spend this mana only to cast instant and sorcery spells", where another card says
    /// "instant or sorcery spells".
    #[must_use]
    pub const fn says_and_spells(self) -> Wording {
        Wording {
            and_spells: true,
            ..self
        }
    }

    /// Whether the card records [`Wording::says_and_spells`].
    #[must_use]
    pub const fn names_and_spells(&self) -> bool {
        self.and_spells
    }

    /// "If it had a counter on it", where another card says "counters".
    #[must_use]
    pub const fn says_a_counter(self) -> Wording {
        Wording {
            a_counter: true,
            ..self
        }
    }

    /// Whether the card records [`Wording::says_a_counter`].
    pub const fn names_a_counter(&self) -> bool {
        self.a_counter
    }

    /// "For each quest counter among permanents you control", where another card says "on
    /// permanents you control".
    #[must_use]
    pub const fn says_among(self) -> Wording {
        Wording {
            among: true,
            ..self
        }
    }

    /// Whether the card records [`Wording::says_among`].
    #[must_use]
    pub const fn names_among(&self) -> bool {
        self.among
    }

    /// "Create a number of tokens equal to the number of +1/+1 counters on this creature",
    /// where another card says "create a token for each", and "draw cards equal to twice the
    /// number of Auras you control", where another says "draw two cards for each".
    #[must_use]
    pub const fn says_number_of(self) -> Wording {
        Wording {
            number_of: true,
            ..self
        }
    }

    /// Whether the card records [`Wording::says_number_of`].
    pub const fn names_the_number(&self) -> bool {
        self.number_of
    }

    /// "Return this card to your hand", where another card says "to its owner's hand".
    #[must_use]
    pub const fn says_your_hand(self) -> Wording {
        Wording {
            your_hand: true,
            ..self
        }
    }

    /// Whether the card records [`Wording::says_your_hand`].
    pub const fn names_your_hand(&self) -> bool {
        self.your_hand
    }

    /// "Add an amount of {C} ... at the beginning of your next main phase", of a delayed ability,
    /// where another card says the time first: "at the beginning of your next main phase, add ...".
    #[must_use]
    pub const fn says_time_last(self) -> Wording {
        Wording {
            time_last: true,
            ..self
        }
    }

    /// Whether the card records [`Wording::says_time_last`].
    pub const fn puts_time_last(&self) -> bool {
        self.time_last
    }

    /// "Other attacking creatures you control with flying get +2/+2", of a trigger where
    /// another card says "each other attacking creature gets".
    #[must_use]
    pub const fn says_others_together(self) -> Wording {
        Wording {
            others_together: true,
            ..self
        }
    }

    /// Whether the card records [`Wording::says_others_together`].
    pub const fn names_others_together(&self) -> bool {
        self.others_together
    }

    /// "Choose target creature. Put four +1/+1 counters ... on that creature", where another
    /// card names the target in the instruction: "put ... on target creature".
    #[must_use]
    pub const fn says_target_first(self) -> Wording {
        Wording {
            target_first: true,
            ..self
        }
    }

    /// Whether the card records [`Wording::says_target_first`].
    pub const fn chooses_target_first(&self) -> bool {
        self.target_first
    }

    /// "All lands have ... and lose all other abilities", of an effect that removes abilities
    /// and then grants one, where another card says "lose all abilities and have".
    #[must_use]
    pub const fn says_losses_last(self) -> Wording {
        Wording {
            losses_last: true,
            ..self
        }
    }

    /// Whether the card names the granted ability before the abilities that are lost.
    #[must_use]
    pub const fn names_losses_last(&self) -> bool {
        self.losses_last
    }

    /// "Double all damage that creatures you control would deal", where another card says
    /// "if a creature you control would deal damage".
    #[must_use]
    pub const fn says_double_all(self) -> Wording {
        Wording {
            double_all: true,
            ..self
        }
    }

    /// Whether the card records [`Wording::says_double_all`].
    pub const fn names_double_all(&self) -> bool {
        self.double_all
    }

    /// "Put that card onto the battlefield under your control", of the card a permanent that died
    /// became, where another card says "return that card to the battlefield".
    #[must_use]
    pub const fn says_put_onto(self) -> Wording {
        Wording {
            puts_onto: true,
            ..self
        }
    }

    /// Whether the card records [`Wording::says_put_onto`].
    pub const fn names_put_onto(&self) -> bool {
        self.puts_onto
    }

    /// "When you spend this mana to cast a Dragon creature spell, it enters with ...", of the
    /// ability that mana triggers ([`crate::Rider::Triggers`]), where another card says "When that
    /// mana is spent to cast ..., that spell ...".
    #[must_use]
    pub const fn says_you_spend(self) -> Wording {
        Wording {
            you_spend: true,
            ..self
        }
    }

    /// Whether the card records [`Wording::says_you_spend`].
    pub const fn names_you_spending(&self) -> bool {
        self.you_spend
    }

    /// "Whenever three or more creatures you control with flying attack", where another card
    /// says "whenever you attack with three or more creatures with flying".
    #[must_use]
    pub const fn says_yours_attack(self) -> Wording {
        Wording {
            yours_attack: true,
            ..self
        }
    }

    /// Whether the card records [`Wording::says_yours_attack`].
    pub const fn names_yours_attack(&self) -> bool {
        self.yours_attack
    }

    /// The text names "you" where the controller carries out an instruction, as "you draw a
    /// card and you lose 1 life" does.
    #[must_use]
    pub const fn says_you(self) -> Wording {
        Wording {
            names_you: true,
            ..self
        }
    }

    /// The text calls what its controller's opponents control what "you don't control", as
    /// Keeper of the Lens does of face-down creatures.
    #[must_use]
    pub const fn says_you_dont_control(self) -> Wording {
        Wording {
            not_yours: true,
            ..self
        }
    }

    /// Whether the text says "you don't control" ([`Wording::says_you_dont_control`]).
    pub const fn says_not_yours(&self) -> bool {
        self.not_yours
    }

    /// The text names "you" in these instructions only, counted from 0 in the order it says
    /// them, as "Draw a card, then you lose 1 life" does for instruction 1.
    #[must_use]
    pub const fn says_you_at(self, you_at: &'static [u8]) -> Wording {
        Wording { you_at, ..self }
    }

    /// Whether the text names "you" in instruction `n` ([`Wording::says_you_at`]).
    pub fn names_you_at(&self, n: usize) -> bool {
        self.you_at.iter().any(|&at| usize::from(at) == n)
    }

    /// How the text joins each instruction to the one before it, in the order it says them.
    /// The renderer chooses the joins after the last one listed.
    #[must_use]
    pub const fn joined(self, joins: &'static [Join]) -> Wording {
        Wording { joins, ..self }
    }

    /// The words the text uses for objects it has named, each with its number: the place,
    /// counting from 0, among all the text's words of these kinds: the card's name, "it",
    /// "its", "them", and "that", "those" or "the" before a [`ReferenceNoun`]. Reminder text
    /// does not count. The renderer ignores a word that could not mean the object there.
    #[must_use]
    pub const fn refers(self, references: &'static [(u8, Reference)]) -> Wording {
        Wording { references, ..self }
    }

    /// Put the duration before what the ability changes.
    #[must_use]
    pub const fn with_duration_first(self) -> Wording {
        Wording {
            duration_first: true,
            ..self
        }
    }

    /// Whether the text leads with the duration of its change.
    pub const fn duration_first(&self) -> bool {
        self.duration_first
    }

    /// Whether the text names "you" ([`Wording::says_you`]).
    pub const fn names_you(&self) -> bool {
        self.names_you
    }

    /// How the text makes the join at `n`, if it says ([`Wording::joined`]).
    pub fn join(&self, n: usize) -> Option<Join> {
        self.joins.get(n).copied()
    }

    /// The words that [`Wording::refers`] lists.
    pub const fn references(&self) -> &'static [(u8, Reference)] {
        self.references
    }
}

impl Face {
    /// How its abilities are worded ([`Face::wordings`]).
    #[must_use]
    pub const fn wordings(self, wordings: &'static [Wording]) -> Face {
        Face { wordings, ..self }
    }

    /// The wording recorded for `ability`, one of this face's own abilities or of those it
    /// grants.
    pub fn wording_of(&self, ability: &crate::Ability) -> Option<Wording> {
        self.wordings.iter().copied().find(|wording| {
            let listed = match wording.ability {
                FaceAbility::Own(ix) => self.abilities.get(ix.index()),
                FaceAbility::Grant(ix) => self.grants.get(ix.index()),
            };
            listed.is_some_and(|listed| std::ptr::eq(listed, ability))
        })
    }
}
