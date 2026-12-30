//! A permanent's own type line and keywords read through its text changes, applied to its
//! layer 1 values before layer 4 reads them ([CR 613.1c]): "Layer 3: Text-changing effects
//! are applied." Its static abilities are read through the same words wherever the layers
//! read them ([`super::reader`]).
//!
//! Implements: none. Applies the text changes that layer 3 reads.
//!
//! [CR 613.1c]: https://yawgatog.com/resources/magic-rules/#R6131c

use crate::state::AbilityMask as _;
use vellum_kernel::derive::Rederive;

use crate::card::{AbilityIx, BasicLandTypes, Face, Types, Words};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{Flag, GrantSource, State};
use crate::table::{GameTable, is_simple};

use super::{Apply, Target, apply, position};

/// What the text changes of a permanent changed of its layer 1 values.
#[derive(Clone, Copy, Default)]
pub(super) struct Changed {
    /// A land's basic land types.
    pub(super) land_types: bool,
    /// An ability of its face is gone: a mana ability its old land type gave it.
    pub(super) removed: bool,
}

impl Changed {
    /// Both changes together.
    pub(super) fn and(self, other: Changed) -> Changed {
        Changed {
            land_types: self.land_types || other.land_types,
            removed: self.removed || other.removed,
        }
    }
}

/// Who reads the part `a` of a static ability as its layer applies: the controller of its
/// permanent as the layers so far left it, and the words of the permanent's text it is read
/// through ([`words_for`]). An emblem's holder reads its ability, which has no permanent. None for an effect of a resolved spell or ability, settled as it
/// began.
pub(super) fn reader<L: Layout>(s: &Rederive<'_, L>, a: &Apply<L>) -> Option<apply::Reader> {
    a.from
        .map(|(from, _)| {
            let i = position::<L>(from);
            apply::Reader {
                you: s.rows()[i].controller,
                words: words_for(s, s.battlefield()[i], a.grant_source),
                at: Some(i),
                emblem: None,
            }
        })
        .or_else(|| {
            let (you, words, emblem) = if let Target::Emblem { player, at } = a.target {
                (player, Words::NONE, Some(at))
            } else if let Target::Graveyard { you, slot } = a.target {
                (you, s.words_of(slot), None)
            } else if let Target::Lingering { you, .. } = a.target {
                (you, Words::NONE, None)
            } else {
                return None;
            };
            Some(apply::Reader {
                you,
                words,
                at: None,
                emblem,
            })
        })
}

/// The wording of a static ability, using the effect that granted it when present.
pub(super) fn words_for<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    source: Option<GrantSource<L>>,
) -> Words {
    source.map_or_else(|| s.words_of(slot), |source| s.grant_source_words(source))
}

/// [`type_line`] for every permanent, with what they changed together and whether a mask of
/// lost abilities ran out of room. Out of line: only a game with a text change comes here.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "the layers read a permanent's printed face up, by each ability's place on it"
)]
pub(super) fn type_lines<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
) -> (Changed, Result<(), Full>) {
    let mut text = Changed::default();
    let mut listed = Ok(());
    for i in 0..s.battlefield().len() {
        let face = s.definition(s.battlefield()[i]).face(t);
        match type_line(s, t, i, face) {
            Ok(changed) => text = text.and(changed),
            Err(full) => listed = Err(full),
        }
    }
    (text, listed)
}

/// Reads the type line and landwalk keywords of the permanent at battlefield index `i`, whose
/// face is `face`, through its words (see [CR 612.1]): "This can apply to any words or symbols
/// printed on that object, but generally affects only that object’s rules text (which appears
/// in its text box) and/or the text that appears in its type line." Nothing while no word of
/// its type line reads otherwise, as in every game without a text change.
///
/// A land whose basic land types change has the intrinsic mana ability of each new one
/// (see [CR 305.6]): "An object with the land card type and a basic land type has the intrinsic
/// ability “{T}: Add [mana symbol],” even if the text box doesn't actually contain that
/// text". A mana ability its face writes out for a basic land type it no longer has is that
/// type's intrinsic ability, which went with the type, so it is gone: a Forest whose
/// "Forest" reads as "Island" taps for {U}, not {G}.
///
/// # Errors
///
/// When the face has more abilities than a mask of lost abilities holds in the layout.
///
/// [CR 612.1]: https://yawgatog.com/resources/magic-rules/#R6121
/// [CR 305.6]: https://yawgatog.com/resources/magic-rules/#R3056
fn type_line<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
    i: usize,
    face: &Face,
) -> Result<Changed, Full> {
    let slot = s.battlefield()[i];
    let line = s.type_line_words(slot);
    let text_words = s.words_of(slot);
    // The type line of a permanent with exchanged text is still its own.
    let words = if s.exchanged_text(slot).is_some() {
        line
    } else {
        text_words
    };
    if !words.changes_subtypes() {
        let d = &mut s.results()[i];
        d.keywords = text_words.landwalk(d.keywords);
        return Ok(Changed::default());
    }
    // A copy keeps the subtypes its exceptions add (see CR 707.9b): they are not words of the
    // type line the copy took.
    let subtypes = if s.object(slot).flags().has(Flag::Copy) {
        let values = s.copiable(slot);
        values.with_excepted_subtypes(t, values.own_subtypes(t, &line))
    } else {
        t.subtypes().of(face.subtypes.read(&words))
    };
    let own_lands = if s.object(slot).flags().has(Flag::Copy) {
        let values = s.copiable(slot);
        (values.own_land_types(t, &Words::NONE)).zip(values.own_land_types(t, &line))
    } else {
        None
    };
    let d = &mut s.results()[i];
    d.subtypes = subtypes;
    d.keywords = text_words.landwalk(d.keywords);
    if !face.types.intersects(Types::LAND) {
        return Ok(Changed::default());
    }
    let printed = BasicLandTypes::of(face.subtypes.read(&Words::NONE));
    let mut now = BasicLandTypes::of(face.subtypes.read(&words));
    if let Some((before, read)) = own_lands {
        // Layer 1 gave the token the mana of the types its creator's text defined.
        d.keywords = d.keywords.minus(before.minus(printed).mana());
        now = read;
    }
    if printed == now {
        return Ok(Changed::default());
    }
    if face.abilities.len() > L::AbilityMask::WIDTH {
        return Err(Full::here());
    }
    let gone = printed.minus(now).mana().intrinsic_mana();
    let kept = now.mana().intrinsic_mana();
    let mut removed = false;
    for (n, ability) in face.abilities.iter().enumerate() {
        let colors = ability.produces().colors;
        if is_simple(ability) && colors != 0 && colors & gone == colors && colors & kept == 0 {
            let n = AbilityIx::new(u8::try_from(n).map_err(|_| Full::here())?);
            d.lost = d.lost.with(n).ok_or(Full::here())?;
            removed = true;
        }
    }
    d.keywords = d.keywords.union(now.minus(printed).mana());
    Ok(Changed {
        land_types: true,
        removed,
    })
}
