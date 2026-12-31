//! Text-changing effects of resolving spells and abilities (see [CR 612.1]): "Some continuous
//! effects change an object’s text." The Effects store keeps each, and every reader of a
//! word reads it through the object's words (`vellum_kernel`'s `effects::text`).
//!
//! Implements: CR 612.2
//!
//! [CR 612.1]: https://yawgatog.com/resources/magic-rules/#R6121

use vellum_card::{
    ChosenKind, Objects, Prompt, Purpose, Subtype, TextChange, TextWord, TextWords, Zone,
};

use vellum_kernel::event::Event;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::lasting;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::interpret::catalog::of_bytes;
use crate::interpret::choices;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::state::Continuous;
use vellum_kernel::chosen::ChosenValue;

/// [`Effect::ChangeText`](vellum_card::Effect::ChangeText): "change the text of [objects] by
/// replacing all instances of [words] [duration]", where the words are "one color word with
/// another or one basic land type with another" or one half of that. The outcome is the
/// objects changed.
///
/// The controller chooses the words as it resolves (see [CR 608.2d]): "If an effect of a spell or
/// ability offers any choices other than choices already made as part of casting the spell,
/// activating the ability, or otherwise putting the spell or ability on the stack, the player
/// announces these while applying the effect." The controller answers two questions: which
/// word to replace, among the words the effect names ([`TextWords`]: all ten, the five color
/// words, the five basic land types or the creature types), and what it becomes, among the other words of
/// its kind. A word the object's text does not have may be replaced, which changes nothing.
/// The new word is another of the same kind, since a color word is replaced with a color word and a land type with a land
/// type ([CR 612.2]): "A text-changing effect changes only those words that are used in the
/// correct way".
///
/// Each object is a spell on the stack or a permanent, with an effect of its own: the text
/// changes on one object compose by their timestamps (see [CR 613.7]), and those on another never
/// meet them, so whether the objects' effects share a timestamp changes nothing.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
/// [CR 612.2]: https://yawgatog.com/resources/magic-rules/#R6122
/// [CR 613.7]: https://yawgatog.com/resources/magic-rules/#R6137
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    words: TextWords,
    duration: vellum_card::Duration,
) -> Result<Outcome<L>, Stop> {
    let you = run.resolution().entry.controller();
    let duration = lasting(duration, you);
    let s = run.state();
    let named = (run.scene().objects(objects))
        .filter(|slot| matches!(s.object(slot).zone(), Zone::Battlefield | Zone::Stack));
    if named.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let change = match words {
        TextWords::CreatureTypesButWall => creature_type_change(run, named, None)?,
        TextWords::CreatureTypesTo(to) => {
            let to = to.read(&run.scene().words());
            creature_type_change(run, named, Some(to))?
        }
        TextWords::ColorsAndLandTypes | TextWords::Colors | TextWords::LandTypes => {
            Some(word_change(run, words, named)?)
        }
    };
    let Some(change) = change else {
        return Ok(Outcome::acted_on(run.state(), named));
    };
    let (game, resolution) = run.resolving();
    for &slot in game.state.in_game_order(game.table, named)?.iter() {
        if !game.state.words_of(slot).has_room_for(change) {
            return Err(Full::here().into());
        }
        let effect = Continuous::Text(game.state.object_ref(slot), change);
        (game.state).start_effect(resolution.entry.card(), effect, duration)?;
    }
    layers::refresh(game.state, game.table, game.sink)?;
    Ok(Outcome::acted_on(game.state, named))
}

/// Asks for a color word or basic land type to replace, of those `words` names, and for the word
/// of its kind that replaces it.
fn word_change<L: Layout>(
    run: &mut Run<'_, '_, L>,
    words: TextWords,
    named: Bitboard<L::Slot>,
) -> Result<TextChange, Stop> {
    let you = run.resolution().entry.controller();
    let (game, resolution) = run.resolving();
    let named_word = of_bytes(|n| TextWord::of_number(n).is_some_and(|word| words.contains(word)));
    let prompt = Prompt::new(Purpose::ReplaceWord);
    let from = choices::catalog_among(
        game,
        resolution,
        you,
        ChosenKind::Word,
        prompt,
        named,
        named_word,
    )?;
    game.sink.note(Event::ValueChosen {
        player: you,
        value: from,
    });
    let from = from.word().expect("a word is chosen as a word");
    let prompt = Prompt::new(Purpose::NewWord);
    let keep = of_bytes(|n| TextWord::of_number(n).and_then(|to| from.to(to)).is_some());
    let to = choices::catalog_among(game, resolution, you, ChosenKind::Word, prompt, named, keep)?;
    game.sink.note(Event::ValueChosen {
        player: you,
        value: to,
    });
    Ok((to.word().and_then(|to| from.to(to))).expect("a new word of the same kind"))
}

/// "One creature type with another. The new creature type can't be Wall.": asks for the type to
/// replace, then for a different one that isn't Wall. Each is chosen as any creature type is, among
/// those the game's cards name and one that stands for every other ([`vellum_kernel::chosen::ANOTHER`]). No text has a
/// type the cards don't name, so replacing that one changes nothing, and it gives no change. As the
/// new type it is one that no card of the game names.
///
/// "One creature type with [`named_type`]" asks only for the type to replace, which may be that type
/// itself. That changes nothing.
fn creature_type_change<L: Layout>(
    run: &mut Run<'_, '_, L>,
    named: Bitboard<L::Slot>,
    named_type: Option<Subtype>,
) -> Result<Option<TextChange>, Stop> {
    let you = run.resolution().entry.controller();
    let (game, resolution) = run.resolving();
    let kind = ChosenKind::CreatureType;
    let numbers = game.table.subtypes();
    let mut choose = |purpose, keep: &dyn Fn(u8) -> bool| -> Result<_, Stop> {
        let prompt = Prompt::new(purpose);
        let keep = of_bytes(keep);
        let value = choices::catalog_among(game, resolution, you, kind, prompt, named, keep)?;
        game.sink.note(Event::ValueChosen { player: you, value });
        let ChosenValue::CreatureType(number) = value else {
            unreachable!("a creature type is chosen as a creature type");
        };
        Ok(number)
    };
    let Some(from) = choose(Purpose::ReplaceCreatureType, &|_| true)? else {
        return Ok(None);
    };
    if let Some(to) = named_type {
        let from = numbers.subtype(from).filter(|&from| from != to);
        return Ok(from.map(|from| TextChange::of_subtypes(from, to)));
    }
    let is_wall = |n| numbers.subtype(n) == Some(Subtype::Wall);
    let to = choose(Purpose::NewCreatureType, &|n| n != from && !is_wall(n))?;
    let to = match to {
        Some(n) => numbers.subtype(n),
        None => numbers.unnamed_creature_type(),
    };
    Ok((numbers.subtype(from).zip(to)).map(|(from, to)| TextChange::of_subtypes(from, to)))
}
