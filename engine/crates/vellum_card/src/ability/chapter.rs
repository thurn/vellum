//! The chapter symbols of a Saga, each with a lore threshold and an effect.

use super::{Ability, Modal};
use crate::trigger::{Trigger, TriggerEvent};

static CHAPTERS: [Trigger; u8::MAX as usize] = {
    let mut chapters = [Trigger::chapters(1, 1); u8::MAX as usize];
    let mut index = 0u8;
    while index < u8::MAX {
        let number = index + 1;
        chapters[index as usize] = Trigger::chapters(number, number);
        index += 1;
    }
    chapters
};

const MAX_CHAPTER_RANGE: u8 = 6;

static CHAPTER_RANGES: [[Trigger; MAX_CHAPTER_RANGE as usize]; MAX_CHAPTER_RANGE as usize] = {
    let mut ranges =
        [[Trigger::chapters(1, 1); MAX_CHAPTER_RANGE as usize]; MAX_CHAPTER_RANGE as usize];
    let mut first = 0u8;
    while first < MAX_CHAPTER_RANGE {
        let mut last = first;
        while last < MAX_CHAPTER_RANGE {
            ranges[first as usize][last as usize] = Trigger::chapters(first + 1, last + 1);
            last += 1;
        }
        first += 1;
    }
    ranges
};

struct Chapters<const FIRST: u8, const LAST: u8>;

impl<const FIRST: u8, const LAST: u8> Chapters<FIRST, LAST> {
    const TRIGGER: Trigger = {
        assert!(FIRST > 0 && FIRST <= LAST);
        Trigger::chapters(FIRST, LAST)
    };
}

impl Ability {
    /// A Saga chapter symbol (see [CR 715.2b]). Put its instructions in [`Ability::effect`].
    ///
    /// # Panics
    ///
    /// If `number` is zero. Sagas start at chapter I.
    ///
    /// [CR 715.2b]: https://yawgatog.com/resources/magic-rules/#R7152b
    pub const fn chapter(number: u8) -> Ability {
        assert!(number > 0);
        Ability::triggered(&CHAPTERS[number as usize - 1])
    }

    /// Consecutive Saga chapter symbols sharing one paragraph and effect (see [CR 715.2c]).
    /// Each symbol triggers separately when its number is reached.
    ///
    /// [CR 715.2c]: https://yawgatog.com/resources/magic-rules/#R7152c
    pub const fn chapters<const FIRST: u8, const LAST: u8>() -> Ability {
        Ability::triggered(&Chapters::<FIRST, LAST>::TRIGGER)
    }

    /// Consecutive Saga chapter symbols sharing a modal ability (see [CR 715.2c], [CR 700.2b]).
    /// Each crossed chapter chooses its own mode (at random when `modal.choose.random` is set)
    /// as that chapter ability is put on the stack.
    ///
    /// # Panics
    ///
    /// If `first` is zero, `first > last`, or `first < last` with `last > 6`.
    ///
    /// [CR 715.2c]: https://yawgatog.com/resources/magic-rules/#R7152c
    /// [CR 700.2b]: https://yawgatog.com/resources/magic-rules/#R7002b
    pub const fn modal_chapter(first: u8, last: u8, modal: &'static Modal) -> Ability {
        assert!(first > 0 && first <= last);
        let trigger = if first == last {
            &CHAPTERS[first as usize - 1]
        } else {
            assert!(last <= MAX_CHAPTER_RANGE);
            &CHAPTER_RANGES[first as usize - 1][last as usize - 1]
        };
        Ability::triggered(trigger).choosing(modal)
    }

    /// The first and last chapter numbers of this ability, if it is a chapter ability.
    pub const fn chapter_numbers(&self) -> Option<(u8, u8)> {
        match self.trigger() {
            Some(Trigger {
                event: TriggerEvent::Chapter { first, last },
                ..
            }) => Some((*first, *last)),
            _ => None,
        }
    }
}
