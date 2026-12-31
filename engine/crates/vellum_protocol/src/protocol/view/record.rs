//! What a view says of one object.

use serde::{Deserialize, Serialize};

use crate::card_records::PrintingIx;

use super::{
    AbilityChange, CardType, CastDuration, Combat, ConditionProgress, CounterView, DesignationView,
    DoorsView, EvidenceView, ExileCastKind, ExileStatus, Facing, Keyword, LevelBar, NamedCounter,
    ObjectId, PowerToughness, Side, StationView, ZoneName,
};

/// Limits on whom a creature may attack, such as Mystic Barrier's, which lets each player attack
/// only the nearest opponent in one direction (see CR 508.1c).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttackLimitView {
    /// The permanents whose abilities set the limits.
    pub by: Vec<ObjectId>,
    /// Whether they leave the creature no opponent it may attack.
    pub everyone: bool,
}

/// What a view says of one object ([`ObjectView`]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag describes independent object state"
)]
pub struct ObjectRecord {
    pub slot: ObjectId,
    pub zone: ZoneName,
    /// Who owns the card. In a shared-deck game a client never reads it for an object in the
    /// shared library or graveyard ([`PlayerView::shared`]), where it is [`SHARED_PILE_SIDE`],
    /// as `controller` is.
    pub owner: Side,
    pub controller: Side,
    /// The name of the face up, which keys its record in the card store
    /// ([`crate::card_records`]); none for a card the viewer has not seen. A face-down
    /// permanent's controller may look at it (CR 708.5): its card's name, for them.
    pub name: Option<String>,
    /// Which printing of the card's name this slot shows, an index into the printing records of
    /// `vellum_card_records`; none is the card's ordinary printing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub printing: Option<PrintingIx>,
    /// The other face of a known multi-face card, when one of its faces is up.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other_face: Option<String>,
    /// On the battlefield: this permanent is showing the back face of a transforming
    /// double-faced card ([CR 712.1](https://yawgatog.com/resources/magic-rules/#R7121)).
    /// When true, `other_face` names the front face it transformed from.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub transformed: bool,
    /// On the battlefield: the doors of a Room. `name` is then its unlocked half's, both names,
    /// or none while both doors are locked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doors: Option<DoorsView>,
    /// Whether a permanent is face up or face down, part of its status (CR 110.5). A face-down
    /// one is a 2/2 creature with no name or text, whatever its card, unless the effect that put
    /// it onto the battlefield says otherwise (CR 708.2a).
    pub facing: Facing,
    pub token: bool,
    /// Number of identical tokens represented by this stack slot (1 for ordinary objects).
    #[serde(
        default = "super::super::one_u64",
        skip_serializing_if = "super::super::is_one_u64"
    )]
    pub count: u64,
    pub tapped: bool,
    /// Can't attack or use its tap abilities yet (CR 302.6), if it is a creature.
    pub summoning_sick: bool,
    pub damage: i64,
    pub counters: Vec<CounterView>,
    /// On the battlefield, the Saga's final chapter number. Its current lore is in
    /// `counters`, and is zero while there is no lore counter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub saga_chapters: Option<u8>,
    /// On the battlefield, a face-up Class's level bars in level order. A bar is an activated
    /// ability ([CR 717.2a]): "[Cost]: This Class’s level becomes N. Activate only if this
    /// Class is level N-1 and only as a sorcery". Paragraphs from a bar to the next say what
    /// that level gives; those before the first bar are level 1's. The last bar is the top level.
    ///
    /// [CR 717.2a]: https://yawgatog.com/resources/magic-rules/#R7172a
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub class_bars: Vec<LevelBar>,
    /// On the battlefield: the card types after continuous effects.
    pub types: Vec<CardType>,
    /// On the battlefield: the permanent was cast for its impending cost and is still
    /// counting down as a noncreature.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub impending: bool,
    /// Power and toughness of a creature permanent after continuous effects. For a visible
    /// creature card elsewhere, the values an ability of that card sets there.
    pub pt: Option<PowerToughness>,
    /// A copy effect can set the numbers that take the place of the printed power and
    /// toughness. The plaque compares `pt` with those numbers before counters and other effects.
    /// For a face-down permanent, the numbers it has instead of 2/2, if it has others.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_pt: Option<[i8; 2]>,
    /// The type line of a face-down permanent that the effect which turned it face down gave a
    /// subtype: "Artifact Creature — Cyberman", "Land — Forest". Both players are told.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face_down_type: Option<String>,
    /// The abilities of a face-down permanent that the effect which put it there listed, as rules
    /// text with one paragraph for each. Both players are told. Its ward is `ward` instead.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face_down_rules: Option<String>,
    /// The name a copy's exception or an effect gives, which the title shows, not `name`'s.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copy_name: Option<String>,
    /// On the battlefield: the keyword abilities it has after continuous effects, printed and
    /// gained alike ([CR 613.1f](https://yawgatog.com/resources/magic-rules/#R6131f): "Layer
    /// 6: Ability-adding effects, keyword counters, ability-removing effects, and effects that
    /// say an object can't have an ability are applied"), so one gained this turn shows.
    pub keywords: Vec<Keyword>,
    /// On the battlefield: the abilities it has gained and lost, which its printed text does
    /// not show and the table marks. Gained ones come first, each in [`MarkedAbility`]'s order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ability_changes: Vec<AbilityChange>,
    /// A face-down permanent's or spell's "Ward {2}", told to both players (CR 702.21a).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ward: Option<String>,
    /// The controller's devotion to the colors the permanent's ability counts (CR 700.5).
    /// This count does not include changes to the creature's power or toughness.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub devotion: Option<u64>,
    /// The charge counters on a face-up permanent with a station symbol, and its symbols.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub station: Option<StationView>,
    /// The evidence that a cost of the card collects, told only to the player who may pay it: a
    /// cost to cast it from their hand or graveyard, or to activate its ability on the
    /// battlefield.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evidence: Option<EvidenceView>,
    /// The creature cards in its controller's graveyard, for a card with an undergrowth ability
    /// (CR 207.2c) in the viewer's hand, or a spell with one on the stack.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub undergrowth: Option<u32>,
    /// The card has escape (CR 702.138), its own or one that an effect grants it, for the broken chain
    /// the table draws on it: in the viewer's hand, in any graveyard and on the stack. A spell
    /// has it whichever way it was cast ([`PaidCost::Escape`] says which).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub escape: bool,
    /// On the battlefield: the permanents that keep this creature from attacking some players,
    /// which the inspector names.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attack_limit: Option<AttackLimitView>,
    /// Live counts for conditional abilities, shown only when the player inspects the object.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub condition_progress: Vec<ConditionProgress>,
    /// In its owner's hand, told only to its owner: what casting it would cost now in `{...}`
    /// notation, when cost reductions or increases (CR 601.2f) make that differ from its mana
    /// cost, as affinity for artifacts does. The card in hand shows it in place of the printed.
    /// In a graveyard, told to every player: the mayhem cost of a card that its discarder may
    /// cast from there this turn in no other way (CR 702.187b).
    /// On top of the viewer's library, where they may cast it for life rather than its mana
    /// cost (CR 118.9): the life, as "4 life".
    /// In the viewer's graveyard, where they may cast it for life beside its other costs
    /// (CR 118.8): both, as "{2}, 3 life" ([`ObjectView::costs_life`]).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<String>,
    /// On the battlefield: its face up has a mana ability ([CR 605.1a]): "An activated ability
    /// is a mana ability if it meets all of the following criteria", one of which is that "it
    /// could add mana to a player’s mana pool when it resolves", as a Treasure's "{T}: Add"
    /// does. The table stands a noncreature artifact with one among the lands.
    ///
    /// [CR 605.1a]: https://yawgatog.com/resources/magic-rules/#R6051a
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub mana_ability: bool,
    pub attached_to: Option<ObjectId>,
    /// The permanent that exiled it until it leaves (CR 610.3).
    pub exiled_by: Option<ObjectId>,
    /// The object whose linked ability exiled it, if that object's other abilities may still
    /// find it among the cards "exiled with" it
    /// ([CR 607.2a](https://yawgatog.com/resources/magic-rules/#R6072a)). For a card with
    /// cipher or haunt, the creature it is encoded on or haunts.
    pub exiled_with: Option<ObjectId>,
    /// Phased out ([CR 702.26b]): on the battlefield by its zone, and treated as though it
    /// does not exist.
    ///
    /// [CR 702.26b]: https://yawgatog.com/resources/magic-rules/#R70226b
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub phased_out: bool,
    /// In the merged zone: the merged permanent this card is part of, drawn under it
    /// ([CR 731.2]).
    ///
    /// [CR 731.2]: https://yawgatog.com/resources/magic-rules/#R7312
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub part_of: Option<ObjectId>,
    /// On the battlefield, for a card a copy effect gives another card's values: the name of
    /// the card it really is ([CR 707.2]), while `name` is the copied card's.
    ///
    /// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub really: Option<String>,
    /// On the battlefield: the value it chose as it entered, by name ("Red", "Goblin",
    /// "Counterspell", "Another card")
    /// ([CR 614.12a](https://yawgatog.com/resources/magic-rules/#R61412a)).
    /// In any zone, the colors circled on a card the viewer knows ("White and Blue").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen: Option<String>,
    /// The chosen value names a player, so the inspector can label it without guessing
    /// from the spelling of a card name.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub chosen_player: bool,
    /// On the battlefield, for a permanent that chose an anchor word: the paragraph of its text
    /// that the word gives it, "• Sultai — Whenever ...", empty where the word gives this card
    /// nothing, as for a Siege that became a copy of another
    /// ([CR 607.2m](https://yawgatog.com/resources/magic-rules/#R6072m)). The face dims the
    /// paragraphs of the other words.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub anchored: Option<String>,
    /// On the battlefield, in a hand and on the stack, for a card that reads what was noted as
    /// its player drafted: the highest number noted, or the names or creature types, one value
    /// to a line. Every player may look at them
    /// ([CR 905.2b](https://yawgatog.com/resources/magic-rules/#R9052b)). Absent where there
    /// is no name or type to show.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub noted: Option<String>,
    /// Rules text and type lines that differ from the printed face. A text change can
    /// alter either (CR 612.1), and a copy exception can add a subtype (CR 707.9b).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub type_line: Option<String>,
    /// On the battlefield: the rules text of each ability that another object grants it, one
    /// paragraph each ([CR 113.2c](https://yawgatog.com/resources/magic-rules/#R1132c)), as
    /// The Tabernacle at Pendrell Vale gives every creature an upkeep trigger. The printed
    /// text has no paragraph for them, and `text` stays none: nothing changed the text.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub granted: Vec<String>,
    /// A custom token's colors, including an empty list for colorless tokens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_colors: Option<Box<[String]>>,
    /// The record key of this token or emblem's printing, if known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub token_printing: Option<Box<str>>,
    pub combat: Option<Combat>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub named_counters: Vec<NamedCounter<i64>>,
    /// The permanent stays tapped the next time it would untap: a tapped permanent with a stun
    /// counter (CR 122.1d).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub doesnt_untap: bool,
    /// This permanent wears a shield while damage is prevented or redirected this turn.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub shielded: bool,
    /// On the battlefield: the permanent does not untap during its controller's next untap
    /// step ([CR 502.3]), because an effect marked it (Frost Breath, an exerted creature).
    /// MTG Arena shows an exerted creature with a mark of its own. A stun counter is
    /// `doesnt_untap` instead.
    ///
    /// [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub skips_next_untap: bool,
    /// On the battlefield: the creature is renowned ([CR 702.112b](https://yawgatog.com/resources/magic-rules/#R702112b)).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub renowned: bool,
    /// On the battlefield: the creature it is paired with by soulbond ([CR 702.95e]), while the
    /// pair holds. Each creature of a pair names the other.
    ///
    /// [CR 702.95e]: https://yawgatog.com/resources/magic-rules/#R70295e
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paired_with: Option<ObjectId>,
    /// In the viewer's own hand: the viewer picked it in a hidden pick of the resolution that
    /// is paused, which moves the picked cards once every player has picked ([CR 101.4a]).
    /// The card remains in the hand; never set for an opponent's card, so the other seat cannot
    /// identify which opposing card was chosen early. On the battlefield: any player picked the
    /// permanent so, to sacrifice it, which every player sees.
    ///
    /// [CR 101.4a]: https://yawgatog.com/resources/magic-rules/#R1014a
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub hidden_pick: bool,
    /// In the viewer's own library: the viewer knows the card and the opponent does not, as
    /// for a card the viewer looks at while resolving a look at the top of their library. The
    /// inspector says so under the card, as MTG Arena's "Private Information" note does.
    /// Never set for the opponent's cards.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub private: bool,
    /// A rule keeps this library's current top card revealed to every player. A card
    /// remembered from a previous look or reveal does not get the open preview.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub revealed_top: bool,
    /// In a player's own graveyard: that player may cast or play it from there, under
    /// flashback, escape or another permission, whatever the step and whether they could pay.
    /// The table shows it at the end of its owner's hand row, face up and ringed apart from the
    /// cards really in it, as MTG Arena does. In a shared graveyard it is set only for the
    /// viewer's permissions.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub castable_from_graveyard: bool,
    /// With `castable_from_graveyard`: a split card whose half with aftermath is all that may be
    /// cast. The table shows that half alone, as MTG Arena does.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub only_aftermath: bool,
    /// In an opponent's hand: the viewer may play the card from there, whatever the step and
    /// whether they could pay. The table shows it at the end of the viewer's hand row.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub playable_from_their_hand: bool,
    /// In exile: the viewer knows the card's face and has permission to play a face
    /// from there this turn, regardless of the current step or whether they could pay, or the card is the viewer's prepare spell copy.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub castable_from_exile: bool,
    /// In exile: the viewer knows the card's face and has a casting permission that opens
    /// after this turn. If another permission is available this turn, the card is marked
    /// by the current permission instead.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub castable_from_exile_later: bool,
    /// The opponent whose hand row shows this public exiled card. This was first used
    /// for adventures, so keep the original wire name for recorded games.
    #[serde(
        rename = "opponentAdventure",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub opponent_exile_player: Option<Side>,
    /// In exile: the card entered exile during the current turn, for the inspector's
    /// "Entered Exile this turn." line.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub entered_exile_this_turn: bool,
    /// In exile: the duration of an active casting permission on this card, visible to any
    /// viewer who knows the card's face so the inspector can show "May Play Until End of Turn".
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exile_permission: Option<CastDuration>,
    /// In exile: why this card may be cast from exile, by casting kind, so the table can show the
    /// matching badge (an open book for an adventure, a warp mark for warp). Every viewer has the
    /// kind of a card on an adventure, an airbent card and a plotted card, and only the player
    /// who may cast it has a warped card's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exile_cast_kind: Option<ExileCastKind>,
    /// In exile: the card is foretold, from its casting permission's status, for the label the
    /// table draws on it. It is labelled only in its owner's view, since the opponent does not
    /// know its face ([CR 702.143a]).
    ///
    /// [CR 702.143a]: https://yawgatog.com/resources/magic-rules/#R702143a
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exile_status: Option<ExileStatus>,
    /// On the battlefield: the designations it has that no counter or status shows, a
    /// Class's level, a solved Case and a prepared creature, in that order.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub designations: Vec<DesignationView>,
}
