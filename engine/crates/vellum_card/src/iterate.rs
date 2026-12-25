//! [`OneAtATime`], which keeps an iterator that many callers share cheap to compile.

/// An iterator that offers only `next` of the one it holds.
///
/// The standard library's adapters compile their loops again for every closure passed to them,
/// through every adapter inside. A function that returns `impl Iterator` made of several adapters
/// is therefore compiled again, whole, for each `filter`, `any` or `fold` a caller adds. Behind
/// this type the inner adapters are compiled once, as one `next`, for all callers.
#[derive(Clone, Debug)]
pub struct OneAtATime<I>(pub I);

impl<I: Iterator> Iterator for OneAtATime<I> {
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        self.0.next()
    }
}
