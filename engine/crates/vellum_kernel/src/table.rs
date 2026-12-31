//! The static card table and the per-game table built from decks and sideboards (architecture §6.4,
//! decision D20).
//!
//! Implements: none. Builds card and deck indexes for a game.

use vellum_card::{
    AbilityKind, CardDef, FaceIx, ManaRestriction, PlayerDesignation, Zone, ZoneSet,
    definition::Shape,
};

use crate::command_zone::CommanderColors;
use crate::event::{EventKind, Listens, ReplacementKind, Replaces};
use crate::format::Format;
use crate::ids::{CardId, CardIx, LargeCardIx, Seat};
use crate::layout::{Layout, PerLayout};
use crate::listener::{self, Listener, Unmatched};
use crate::mana_memory;
use crate::payable::{self, Unpayable};
use crate::replacement::{self, Unreplaced};
use crate::rule_changes::{self, RuleChanges, Rules, Unchecked};
use crate::static_ability::{self, Unapplied};
use crate::subtypes::{GameSubtypes, SubtypeNumbers};
use listeners::{Indexed, found_where_they_work};
use lists::{Lists, gather_extra, gather_lists};

mod affected_durations;
mod ante;
mod attractions;
mod capability;
mod cards;
mod counted_mana;
mod deck_colors;
mod draft;
mod dungeons;
mod face_facts;
mod goals;
mod graveyard_mana;
mod inherent;
mod layer_faces;
mod listeners;
mod lists;
mod mana_abilities;
mod mana_face;
mod names;
mod queries;
mod resolved_names;
mod reveal_mana;
mod ring;
mod rules;
mod sheets;
mod source_order;
mod tap_x_mana;
mod token_choices;

pub use crate::payable::{ANY_COLOR, is_instant_mana, outlets::*};
pub use capability::{Capabilities, Capability};
pub use cards::CardTable;
pub use counted_mana::{counted_removal, counted_term, least_removed};
pub use face_facts::FaceFacts;
pub use graveyard_mana::is_graveyard_mana;
pub use layer_faces::LayerFace;
pub use mana_abilities::{
    MOST_X_IN_PAYMENT, announces_x, has_dynamic_kinds, has_other_ability, is_bare_mana_price,
    is_consumed, is_consumed_with_mana_price, is_costly, is_energy_price, is_exert_price,
    is_granted_consumed, is_granted_with_life_price, is_granted_with_mana_price, is_hand_mana,
    is_life_price, is_planned, is_priced, is_restricted_grant, is_simple, is_sorcery_mana,
    is_tap_for_mana, is_tap_with_mana_price, is_unlimited, is_untap_with_mana_price, mana_energy,
    mana_life, put_counter, removed_counter,
};
pub use mana_face::{ManaFace, land_mana};
pub use reveal_mana::{RevealMana, reveal_mana};
pub use tap_x_mana::tap_x_mana;

/// A decklist: how many of each card, by name.
pub type Decklist = [(u8, &'static str)];

/// Why a [`GameTable`] could not be built.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TableError {
    /// A decklist names a card the [`CardTable`] does not have.
    UnknownCard(&'static str),
    /// A sideboard has more cards than the format allows: in the shared-deck format, any.
    SideboardTooLarge { player: Seat, count: usize },
    /// The shared-deck format takes one list, the shared library, as the first player's deck,
    /// and was given a second player's deck as well.
    SecondDeck { count: usize },
    /// A game of `count` seats, which its format does not allow ([`Format::seats`]), or a
    /// sideboard or commander for a seat that has no deck.
    Seats { count: usize },
    /// A seat's commander list holds `count` cards: in a Commander game it must hold one or
    /// two ([`crate::command_zone::COMMANDERS`]), and in a format without commanders ([`crate::format::DeckRole::Commander`]) none.
    Commander { player: Seat, count: usize },
    /// A Commander seat's companion list holds a card without a companion ability: it would be
    /// a sideboard, which Commander games do not use (see CR 903.5f).
    NotCompanion { player: Seat },
    /// An entry marks colors on a card that does not ask for as many.
    DeckColors { card: &'static str },
    /// A card of the game, or a token or emblem one makes, has a triggered ability the engine
    /// has no code to match ([`listener::listens_to`]): it would never trigger, so no game
    /// is played with it.
    Trigger {
        card: &'static str,
        unmatched: Unmatched,
    },
    /// A card of the game, or a token or emblem one makes, has an ability other than a
    /// triggered one that says it works in a zone its kind is not found in
    /// ([`listener::found_where_it_works`]): it would work only where its kind does, so no
    /// game is played with it.
    Zone { card: &'static str },
    /// A card of the game, or a token or emblem one makes, grants an ability the engine
    /// does not read when it is granted ([`listener::read_when_granted`]): anything but an
    /// activated ability, a plain mana ability, toxic, riot, a static ability the layers apply or
    /// a combat requirement about its own permanent. A card is also refused when a copy exception
    /// of it gives an ability the engine does not read on a copy ([`listener::kept_with_grants`]).
    /// The ability would silently do nothing, so no game is played with the card.
    Granted { card: &'static str },
    /// A card of the game, or a token or emblem one makes, has a static ability whose
    /// continuous effect the layers have no code to apply ([`static_ability::applied`]): it
    /// would change nothing, so no game is played with it.
    Static {
        card: &'static str,
        unapplied: Unapplied,
    },
    /// A card of the game, or a token or emblem one makes, has a replacement effect the
    /// engine has no code to apply ([`replacement`]): the event would happen as if it were
    /// not there, so no game is played with it.
    Replacement {
        card: &'static str,
        unreplaced: Unreplaced,
    },
    /// A card of the game, or a token or emblem one makes, names a rule change the rules
    /// have no check for ([`rule_changes`]): it would change nothing, so no game is played
    /// with it.
    Rule {
        card: &'static str,
        unchecked: Unchecked,
    },
    /// A filter of a card of the game, or of a token or emblem one makes, names players the
    /// engine does not read in a filter ([`crate::filter::reads`]): "that player controls",
    /// "its owner controls".
    Players { card: &'static str },
    /// A card of the game, or a token or emblem one makes, creates a token or an emblem it
    /// does not list among what it creates ([`CardDef::tokens`]): the game would have no
    /// card for it, so no game is played with it.
    Unlisted {
        card: &'static str,
        creates: &'static str,
    },
    /// A card of the game, or a token or emblem one makes, has a cost the engine has no
    /// code to pay ([`payable`]): it would be played without paying it, so no game is played
    /// with it.
    Cost {
        card: &'static str,
        unpayable: Unpayable,
    },
    /// The cards of the game, with the tokens and emblems they make, print, ask about or
    /// give more subtypes than a state numbers ([`crate::subtypes::GAME_SUBTYPES`]).
    Subtypes { count: usize },
    /// A card of the game, or a token or emblem one makes, has a mana change
    /// ([`vellum_card::ManaChange`]) that the engine does not support yet.
    ManaChange { card: &'static str },
    /// A card uses [`vellum_card::StatValue::Amount`] "equal to" where nothing evaluates it
    /// ([`crate::filter`] lists the places that do).
    ManaValue { card: &'static str },
    /// A supplement names a printing of an Attraction that the catalog does not have
    /// ([`CardTable::attraction`]).
    UnknownAttraction(vellum_card::AttractionPrint),
    /// A player of a shared-deck game brings an Attraction deck. The shared library takes the
    /// slots that the deck would be dealt into.
    SharedSupplements,
}

/// The format and card indices for a game. Search threads share the table read-only.
/// The same table serves every layout. [`crate::State::deal`] and
/// [`crate::State::try_relayout`] check that the layout can represent all its [`CardId`]s.
#[derive(Clone, Debug)]
pub struct GameTable {
    format: Format,
    cards: &'static CardTable,
    defs: Vec<&'static CardDef>,
    /// The colors marked on its cards ([`GameTable::marked_colors`]).
    deck_colors: deck_colors::DeckColors,
    /// The order each seat's alike mana sources are spent in ([`GameTable::source_order`]).
    source_order: source_order::SourceOrder,
    /// Each seat's deck as game indices, in decklist order: one list for each seat.
    decks: Vec<Vec<usize>>,
    /// Each seat's sideboard, as `decks` holds the decks.
    sideboards: Vec<Vec<usize>>,
    /// Each seat's commander, as `decks` holds the decks: empty in a format without commanders.
    pub(crate) commanders: Vec<Vec<usize>>,
    /// Each seat's commander's color identity as its deck was built, and the colors its owner may
    /// choose for a commander that asks before the game begins
    /// ([`GameTable::commander_identity`]): empty in a format without commanders.
    pub(crate) commander_colors: CommanderColors,
    /// Each seat's Attraction deck and the printing each of its game indices is.
    attractions: attractions::Attractions,
    /// Per game index, the event kinds its triggered abilities listen to.
    listens: Vec<Listens>,
    /// Every kind any card of the game listens to.
    listens_any: Listens,
    /// Per game index, the kinds of event its static abilities replace, and
    /// [`Replaces::PLAYER_RULE_CHANGE`] if one of them changes a rule for players.
    replaces: Vec<Replaces>,
    /// Every kind any card of the game replaces, and whether any changes a rule for players.
    replaces_any: Replaces,
    /// Those of `replaces_any` that only an ability of a permanent on the battlefield replaces
    /// ([`GameTable::replaces_only_in_play`]).
    replaces_only_in_play: Replaces,
    /// Every triggered ability of the game's cards under the kind of event it listens to:
    /// each card's in turn, in the order its faces list them.
    listeners: Vec<Listener>,
    /// Per game index, where its listeners start in `listeners`, and after the last where
    /// they end.
    listeners_from: Vec<u32>,
    /// The triggered abilities that work in a zone of [`listener::AWAY`], as `listeners` holds
    /// those that work on the battlefield: an ability that works in both is in both.
    away_listeners: Vec<Listener>,
    /// Per game index, where its listeners start in `away_listeners`, and after the last
    /// where they end.
    away_from: Vec<u32>,
    /// Per game index, the zones of [`listener::AWAY`] in which some triggered ability of it
    /// works.
    works_away: Vec<ZoneSet>,
    /// Every zone any card of the game has a triggered ability that works in, but the
    /// battlefield.
    zones_away: ZoneSet,
    /// Every kind of event the abilities of `away_listeners` listen to, and those the triggered
    /// abilities copy exceptions give listen to ([`Capability::GivesTriggers`]), and those the
    /// triggered abilities continuous effects grant listen to ([`Capability::GrantsTriggers`]):
    /// all are matched apart from the faces of the battlefield's definitions.
    listens_away: Listens,
    /// `listens_any` and `listens_away` together: whether to match an event at all, in one AND.
    listens_anywhere: Listens,
    /// Each card's triggered abilities that a continuous effect grants other permanents, as
    /// [`GameTable::granted_trigger`] reads them ([`Capability::GrantsTriggers`]).
    granted: Indexed,
    /// Per game index, the facts of its first two faces.
    faces: Vec<[FaceFacts; 2]>,
    priority: Vec<face_facts::PriorityFacts>,
    activation_zones: ZoneSet,
    layer_faces: Vec<LayerFace>,
    /// Per game index, the rule changes the static abilities of its first two faces make.
    /// Apart from the facts, which the scans of every permanent copy and which stay two
    /// words.
    face_rules: Vec<[Rules; 2]>,
    /// Per game index, the rule changes the static abilities of any of its faces make.
    rules: Vec<Rules>,
    /// The game index of [`vellum_card::FACE_DOWN_COPY`], in the width of each layout's
    /// ([`GameTable::face_down_copy`]); index 0, never read, in a width that does not number
    /// it.
    face_down_copy: (CardIx, LargeCardIx),
    /// The game index of [`vellum_card::FACE_DOWN_WARD_CARD`] in the width of each layout's, if
    /// a card of the game can cloak or has disguise ([`GameTable::face_down_ward`]).
    face_down_ward: Option<(CardIx, LargeCardIx)>,
    /// The same of [`vellum_card::FACE_DOWN_ARTIFACT_5_5_CARD`], if a card of the game puts cards
    /// onto the battlefield as such ([`GameTable::face_down_artifact`]).
    face_down_artifact: Option<(CardIx, LargeCardIx)>,
    /// Face-down basic land card indices in basic-land order ([`GameTable::face_down_land`]).
    face_down_lands: [Option<(CardIx, LargeCardIx)>; 5],
    /// The same of [`vellum_card::FACE_DOWN_TYPED_CARDS`], in its order.
    face_down_typed: [Option<(CardIx, LargeCardIx)>; 2],
    /// The cards of face-down creatures with listed abilities ([`GameTable::face_down_spec`]).
    face_down_specs: [Option<(CardIx, LargeCardIx)>; 1],
    /// Whether a card of the game has an activated ability that may do nothing
    /// ([`vellum_card::Ability::needs`]), so that no other game pays to check.
    needy: bool,
    /// A bit per [`Capability`] a card of the game has.
    capabilities: Capabilities,
    /// The place of each count of the Trackers store a card of the game reads
    /// ([`GameTable::tally_place`]).
    pub(crate) tallies: crate::trackers::Tallies,
    /// The rule changes the cards of the game name, numbered.
    rule_changes: RuleChanges,
    /// The mana restrictions the cards of the game name, numbered ([`crate::mana_memory`]).
    pub(crate) restrictions: Vec<&'static ManaRestriction>,
    /// What the cards of the game ask of a mana's source ([`mana_memory::marks`]).
    pub(crate) mana_marks: mana_memory::marks::ManaMarks,
    /// The subtypes the cards of the game name, numbered.
    subtypes: SubtypeNumbers,
    /// Catalog numbers for the distinct names a player may choose ([`GameTable::names`]).
    names: Vec<usize>,
    /// Additional face names. Their catalog numbers start after the card indices.
    additional_face_names: Vec<&'static str>,
    /// Per game index, the printed subtypes of its first two faces by those numbers.
    face_subtypes: Vec<[GameSubtypes; 2]>,
    /// The abilities of each face whose presence depends on a designation, and the anchor words.
    designated: face_facts::Designated,
    /// By [`PlayerDesignation::index`], the game index of the definition that holds the
    /// designation's abilities ([`vellum_card::Shape::Designation`]), in the width of each
    /// layout, if the game has it.
    designations: [Option<(CardIx, LargeCardIx)>; PlayerDesignation::ALL.len()],
    /// The game index of the definition that holds the inherent ability of speed
    /// ([`vellum_card::designations::SPEED`]), in the width of each layout, if the game has it.
    speed: Option<(CardIx, LargeCardIx)>,
    /// The game indices of its dungeons, in order ([`GameTable::dungeon`]).
    dungeons: Vec<usize>,
    /// The game indices of the tokens and named cards its cards offer a choice of, in order
    /// ([`GameTable::token_choice`]).
    token_choices: Vec<usize>,
    /// [`GameTable::batches`].
    batches: bool,
    /// [`GameTable::for_ante`].
    stakes: ante::Stakes,
    /// Per game index of a card with an effect that lasts while what it affects has a counter or
    /// passes a filter, which ([`GameTable::kept_by_counter`], [`GameTable::kept_by_filter`]).
    kept_by: Vec<(usize, affected_durations::Keeps)>,
    /// The names resolving effects set, numbered ([`GameTable::resolved_name`]).
    resolved_names: Vec<&'static str>,
    /// The protections that stored effects name by number ([`GameTable::protection`]).
    protections: Vec<vellum_card::Protection>,
    /// [`GameTable::draft_notes`].
    draft_notes: [&'static [vellum_card::DraftNotes]; Seat::MAX],
    /// For each player's notes that name cards removed from the draft face up, the keywords
    /// printed on the creature cards among them.
    removed_draft_keywords: Vec<(Seat, &'static str, vellum_card::Keywords)>,
    /// [`GameTable::registered_sheets`].
    sheets: [Vec<vellum_card::SheetId>; Seat::MAX],
    /// The players' win goals and each card's relevance to them ([`GameTable::has_win_goal`]).
    goals: goals::Goals,
}

/// A card's replacement mask ([`Replaces`]), with the rule changes its abilities name numbered
/// in `rule_changes`; or the first of its abilities the engine has no code for.
fn replaced(def: &CardDef, rule_changes: &mut RuleChanges) -> Result<Replaces, TableError> {
    let replaces = replacement::check(def).map_err(|unreplaced| TableError::Replacement {
        card: def.name,
        unreplaced,
    })?;
    let changes =
        rule_changes::number(def, rule_changes).map_err(|unchecked| TableError::Rule {
            card: def.name,
            unchecked,
        })?;
    let mana_change = if def.faces.iter().any(|f| {
        f.abilities
            .iter()
            .any(|a| a.kind() == AbilityKind::ManaChange)
    }) {
        Replaces::MANA_CHANGE
    } else {
        Replaces::NONE
    };
    Ok(replaces | changes | mana_change)
}

/// Whether every token and emblem `def`'s effects create is one of `defs`, the cards of a
/// game: those its decks name and those they list among what they create.
fn listed(def: &CardDef, defs: &[&'static CardDef]) -> Result<(), TableError> {
    let mut unlisted = None;
    def.creates(&mut |made| {
        if !defs.iter().any(|d| std::ptr::eq(*d, made)) {
            unlisted.get_or_insert(made.name);
        }
    });
    def.gives(&mut |designation| {
        if !defs
            .iter()
            .any(|d| d.shape == Shape::Designation(designation))
        {
            unlisted.get_or_insert(lists::designation_name(designation));
        }
    });
    match unlisted {
        Some(creates) => Err(TableError::Unlisted {
            card: def.name,
            creates,
        }),
        None => Ok(()),
    }
}

/// Whether the layers apply every static ability of each emblem `def` gives a player
/// ([`static_ability::check_emblem`]).
fn emblems_applied(def: &CardDef) -> Result<(), TableError> {
    let mut refused = Ok(());
    def.emblems(&mut |emblem| {
        if refused.is_ok() {
            refused =
                static_ability::check_emblem(emblem).map_err(|unapplied| TableError::Static {
                    card: emblem.name,
                    unapplied,
                });
        }
    });
    refused
}

impl GameTable {
    fn from_lists(
        format: Format,
        cards: &'static CardTable,
        lists: Lists<'_>,
        extra: &[&'static CardDef],
    ) -> Result<Self, TableError> {
        let mut defs = Vec::new();
        let mut deck_colors = deck_colors::DeckColors::default();
        let (indices, outside, commanders) =
            gather_lists(format, cards, lists, (&mut defs, &mut deck_colors))?;
        let attractions =
            attractions::Attractions::gather(format, cards, lists.supplements, &mut defs)?;
        gather_extra(&mut defs, cards, extra);
        let last = defs.len() - 1;
        let subtypes =
            SubtypeNumbers::new(&defs).map_err(|count| TableError::Subtypes { count })?;
        let mut capabilities = Capability::of_game(&defs, &subtypes);
        inherent::add(&mut defs, &mut capabilities);
        let widths = |i| {
            (
                CardIx::try_from_index(i).unwrap_or_default(),
                LargeCardIx::try_from_index(i).unwrap_or_default(),
            )
        };
        let face_down_copy = widths(last);
        let held = |card: &'static CardDef| {
            defs.iter()
                .position(|&def| std::ptr::eq(def, card))
                .map(widths)
        };
        let face_down_ward = held(&vellum_card::FACE_DOWN_WARD_CARD);
        let face_down_artifact = held(&vellum_card::FACE_DOWN_ARTIFACT_5_5_CARD);
        let face_down_lands = std::array::from_fn(|i| held(&vellum_card::FACE_DOWN_LAND_CARDS[i]));
        let face_down_typed = std::array::from_fn(|i| held(&vellum_card::FACE_DOWN_TYPED_CARDS[i]));
        let face_down_specs = std::array::from_fn(|i| held(&vellum_card::FACE_DOWN_SPEC_CARDS[i]));
        for def in &defs {
            listed(def, &defs)?;
            payable::check(def).map_err(|unpayable| TableError::Cost {
                card: def.name,
                unpayable,
            })?;
            mana_abilities::check_mana_changes(def)?;
            emblems_applied(def)?;
        }
        let mut here = Indexed::default();
        let mut away = Indexed::default();
        let mut replaces = Vec::with_capacity(defs.len());
        let mut rule_changes = RuleChanges::default();
        let mut given = Listens::NONE;
        let mut delayed = Listens::NONE;
        let mut granted = Indexed::default();
        for def in &defs {
            granted.push_granted(def);
            let (of, delayed_events) =
                listener::of(def).map_err(|unmatched| TableError::Trigger {
                    card: def.name,
                    unmatched,
                })?;
            delayed |= delayed_events;
            given |= listener::given(def).map_err(|unmatched| TableError::Trigger {
                card: def.name,
                unmatched,
            })?;
            given |= listener::gained_in_exile(def).map_err(|unmatched| TableError::Trigger {
                card: def.name,
                unmatched,
            })?;
            found_where_they_work(def)?;
            static_ability::check(def).map_err(|unapplied| TableError::Static {
                card: def.name,
                unapplied,
            })?;
            for ability in (def.faces.iter()).flat_map(|f| f.abilities.iter().chain(f.grants)) {
                (rule_changes.add_each_turn_cast(ability))
                    .and_then(|()| rule_changes.add_foretell_grant(ability))
                    .and_then(|()| rule_changes.add_card_keyword_grants(ability))
                    .and_then(|()| rule_changes.add_suspend_cost_grant(ability))
                    .map_err(|unchecked| TableError::Rule {
                        card: def.name,
                        unchecked,
                    })?;
            }
            if !crate::filter::reads_players_of(def) {
                return Err(TableError::Players { card: def.name });
            }
            replaces.push(replaced(def, &mut rule_changes)?);
            if !crate::filter::reads_mana_value_of(def) {
                return Err(TableError::ManaValue { card: def.name });
            }
            here.push(of.iter().filter(|l| l.zones.contains(Zone::Battlefield)));
            away.push(
                of.iter()
                    .filter(|l| !l.zones.without(ZoneSet::BATTLEFIELD).is_empty()),
            );
            away.gives_its_spell(crate::elsewhere::listens(def));
        }
        let (here, away, mut granted) = (here.finish(), away.finish(), granted.finish());
        // Any card of the game may lend a permanent its triggered abilities.
        if capabilities.contains(Capability::LendsTriggers) {
            granted.all |= here.all;
        }
        let listens_granted = granted.all;
        let mut zones_away = away.zones.iter().fold(ZoneSet::NONE, |a, &b| a.union(b));
        if capabilities.contains(Capability::GivesExiledTriggers) {
            zones_away = zones_away.union(ZoneSet::EXILE);
        }
        let listens_away = away.all | given | granted.all;
        let listens_any = here.all;
        let listens_anywhere = listens_any | listens_away | delayed;
        let mut replaces_any = replaces.iter().fold(Replaces::NONE, |a, &b| a | b);
        let only_in_play = replacement::only_in_play(&defs, &replaces);
        let of_cards = replaces_any;
        // A spell that goes to the bottom of a library rather than to a graveyard, and an effect
        // that exiles what would go there: its controller chooses which applies (see CR 616.1).
        if replaces_any.replaces(ReplacementKind::Move) && capability::bottoms_spells(&defs) {
            replaces_any = replaces_any | ReplacementKind::MoveChoice;
        }
        // A card may have a madness of its own and one that a rule change gives it, and its owner
        // chooses which applies as it is discarded (see CR 616.1).
        if rule_changes.gives_madness() {
            replaces_any = replaces_any | ReplacementKind::MoveChoice;
        }
        replaces_any |= capability::ordered_replacements(&defs, capabilities);
        // What an effect or a rule change replaces, it replaces with no permanent's ability.
        let replaces_only_in_play = if replaces_any == of_cards
            && capability::ordered_replacements(&defs, capabilities) == Replaces::NONE
        {
            only_in_play
        } else {
            Replaces::NONE
        };
        let needy = defs.iter().any(|d| {
            d.faces
                .iter()
                .flat_map(|f| f.abilities)
                .any(|a| a.needs().is_some())
        });
        let faces = face_facts::of_cards(&defs, capabilities);
        let (face_rules, rules) = rule_changes.of_cards(&defs);
        let face_subtypes = subtypes.of_cards(&defs);
        let layer_faces = (0..defs.len())
            .map(|card| {
                let def = defs[card];
                // Placeholder definitions can have no printed face.
                let face = def.faces.first().unwrap_or_else(|| def.face(FaceIx::DOWN));
                LayerFace::new(
                    face,
                    face_subtypes[card][0],
                    faces[card][0],
                    here.kinds[card],
                    replaces[card],
                    face_rules[card][0].common(rule_changes.of_players()),
                )
            })
            .collect();
        let (names, additional_face_names) = names::card_names(&defs);
        let restrictions = mana_memory::number(&defs, &rule_changes);
        let mana_marks = mana_memory::marks::ManaMarks::of(&defs);
        capabilities |= listeners::block_declaration_rules(capabilities, listens_anywhere);
        capabilities |= capability::before_state_actions(capabilities, listens_anywhere);
        capabilities |= capability::after_instruction(capabilities, listens_anywhere);
        capabilities |= capability::life_gain_rules(capabilities, &rule_changes, replaces_any);
        capabilities |= capability::damage_as_counters(&rule_changes);
        capabilities |= capability::target_prices(&rule_changes);
        if listens_anywhere.intersects(Listens::LOOKING_BACK) {
            capabilities |= Capability::LooksBackOnLeaving.bit();
        }
        let designated = face_facts::designated_by_face(&defs, capabilities);
        let designations = PlayerDesignation::ALL.map(|designation| {
            let at = defs
                .iter()
                .position(|d| d.shape == Shape::Designation(designation))?;
            Some((
                CardIx::try_from_index(at).unwrap_or_default(),
                LargeCardIx::try_from_index(at).unwrap_or_default(),
            ))
        });
        let speed = defs
            .iter()
            .position(|d| std::ptr::eq(*d, &raw const vellum_card::designations::SPEED))
            .map(|at| {
                (
                    CardIx::try_from_index(at).unwrap_or_default(),
                    LargeCardIx::try_from_index(at).unwrap_or_default(),
                )
            });
        // Each seat's cards: its deck, its sideboard and its commander.
        let held: Vec<Vec<usize>> = (indices.iter().enumerate())
            .map(|(seat, deck)| {
                let others = [&outside, &commanders].map(|lists| lists.get(seat));
                (deck.iter())
                    .chain(others.into_iter().flatten().flatten())
                    .copied()
                    .collect()
            })
            .collect();
        let stakes = ante::of_cards(&defs, &held);
        let kept_by = affected_durations::of(&defs);
        let resolved_names = resolved_names::of(&defs);
        let protections = crate::protection::of(&defs);
        let (tally_reads, tally_layers) = capability::tallies_read(&defs);
        // The five first counts keep their own places through their capabilities; each other
        // count a card reads takes the lowest place left.
        let tallies = crate::trackers::Tallies::assign(
            |c| capabilities.contains(c),
            &tally_reads,
            tally_layers,
            capability::history_filters(&defs)?,
            rule_changes.counting_spells(),
            capability::counted_casts(&defs)?,
            capability::entered_filters(&defs)?,
        );
        let mut listens_anywhere = listens_anywhere | tallies.listens();
        // Permanents are marked as counters are put on them, so the game raises that event for a
        // card that asks later in the turn and has no trigger on it.
        if capabilities.contains(Capability::FirstCounters) {
            listens_anywhere |= Listens::event(EventKind::CountersPut);
        }
        let (priority, activation_zones) = face_facts::priority_facts(&defs);
        let mut table = Self {
            priority,
            activation_zones,
            dungeons: dungeons::numbered(&defs),
            token_choices: token_choices::numbered(&defs, cards),
            format,
            cards,
            deck_colors,
            source_order: source_order::SourceOrder::new(&defs, &indices),
            defs,
            decks: indices,
            sideboards: outside,
            commanders,
            commander_colors: CommanderColors::default(),
            attractions,
            listens: here.kinds,
            listens_any: listens_any | listens_granted,
            replaces,
            replaces_any,
            replaces_only_in_play,
            listeners: here.listeners,
            listeners_from: here.from,
            away_listeners: away.listeners,
            away_from: away.from,
            works_away: away.zones,
            zones_away,
            listens_away: capability::merged_listen_away(capabilities, listens_away, listens_any),
            listens_anywhere,
            granted,
            faces,
            layer_faces,
            face_rules,
            rules,
            face_down_copy,
            face_down_ward,
            face_down_artifact,
            face_down_lands,
            face_down_typed,
            face_down_specs,
            needy,
            tallies,
            capabilities,
            rule_changes,
            restrictions,
            mana_marks,
            subtypes,
            face_subtypes,
            designated,
            designations,
            speed,
            names,
            additional_face_names,
            batches: true,
            stakes,
            kept_by,
            resolved_names,
            protections,
            draft_notes: [&[]; Seat::MAX],
            removed_draft_keywords: Vec::new(),
            sheets: Default::default(),
            goals: goals::Goals::default(),
        };
        let shortcut_wins = goals::shortcut_wins(table.shortcuts());
        table.goals = goals::Goals::new(&table.defs, &held, shortcut_wins);
        Ok(table)
    }
}

/// Each layout's game index ([`Layout::Card`]), as a family [`Layout::of`] chooses from.
struct GameIndex;

impl PerLayout for GameIndex {
    type Of<L: Layout> = L::Card;
}

#[cfg(test)]
mod tests;
