//! The permission to play some of the cards that a player exiled
//! ([`Governed::PlayFromYourExile`]): "You may play lands and cast noncreature spells from among cards
//! you exiled that have fetch counters on them, and you may spend mana as though it were mana of any
//! color to cast those spells."
//!
//! Implements: none. A permission to cast is the casting module's (see CR 601.3).

use vellum_card::{ExiledCasts, Governed};

use crate::bitboard::Bitboard;
use crate::card::Face;
use crate::casting::land::face::land_face;
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::{Capability, GameTable};

use super::{PLAYABLE, accepted, castable_faces};

/// The cards that `player` exiled and that each permanent lets them play, with what it says of
/// casting them. A card can be cast as those of its faces that the permission accepts: as `face`, or
/// as any of them if none is given. A land card is among the cards when no face is given. "You
/// exiled" asks who controlled the spell or ability as it exiled the card
/// ([`State::made_exiled_by`]), whatever has become of its source.
pub(super) fn permitted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: Option<&Face>,
) -> impl Iterator<Item = (Bitboard<L::Slot>, ExiledCasts)> {
    let rules = if t.can(Capability::ReadsWhoExiled) {
        Some(rule_change::makers(s, t, RuleKind::PlayFromExile))
    } else {
        None
    };
    rules
        .into_iter()
        .flatten()
        .filter_map(move |(maker, id, you)| {
            let Governed::PlayFromYourExile { cards, spells } = t.rule(id).what else {
                return None;
            };
            if you != player {
                return None;
            }
            let cards = accepted(s, t, maker, you, cards).filter(|slot| {
                s.made_exiled_by(slot, player)
                    && match face {
                        Some(face) => {
                            rule_change::accepts_cast(s, t, player, slot, spells, face, 0)
                        }
                        None => {
                            land_face(s, t, slot).is_some()
                                || castable_faces(s, t, slot)
                                    .any(|face| {
                                        rule_change::accepts_cast(
                                            s, t, player, slot, spells, face, 0,
                                        )
                                    })
                        }
                    }
            });
            let terms = ExiledCasts {
                any_color: true,
                spells: Some(spells),
                ..PLAYABLE
            };
            Some((cards, terms))
        })
}
