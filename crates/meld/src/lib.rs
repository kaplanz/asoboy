//! Field-wise merging of values.
//!
//! `meld` combines two values of the same type into one. The central trait is
//! [`Meld`], which can be derived for structs to meld each field in turn. It is
//! useful for layering values from different sources, such as options from the
//! command-line over those from a file.
//!
//! An [`Option`] keeps its own value, and is only filled when it is [`None`].
//! Other fields can select a strategy, which is any function or closure that
//! takes the left value by mutable reference and the right value by move. Some
//! common strategies are provided by this crate.
//!
//! # Examples
//!
//! ```
//! use meld::Meld;
//!
//! #[derive(Debug, PartialEq, Meld)]
//! struct Options {
//!     name: Option<String>,
//!     #[meld(with = meld::unset)]
//!     jobs: u32,
//!     #[meld(with = meld::append)]
//!     paths: Vec<String>,
//! }
//!
//! // Define options in order of precedence
//! let mut args = Options {
//!     name: None,
//!     jobs: 8,
//!     paths: vec!["a".into()],
//! };
//! let file = Options {
//!     name: Some("demo".into()),
//!     jobs: 2,
//!     paths: vec!["b".into()],
//! };
//!
//! // Meld the file into the arguments
//! args.meld(file);
//!
//! assert_eq!(args.name.as_deref(), Some("demo"));
//! assert_eq!(args.jobs, 8);
//! assert_eq!(args.paths, ["a", "b"]);
//! ```

#![warn(clippy::pedantic)]

// Resolve derived paths in tests
#[cfg(test)]
extern crate self as meld;

/// Derives an implementation of the [`Meld`] trait.
///
/// # Usage
///
/// Each field is melded with its own [`Meld`] implementation, unless changed
/// using the `#[meld(...)]` helper attribute. It accepts one of the following
/// options:
///
/// - `with = <expr>` melds the field with a strategy, given as a path to a
///   function or as a closure that captures nothing.
/// - `skip` leaves the field unchanged.
///
/// When used on the struct itself, `with` sets the strategy of every field
/// without an attribute of its own.
///
/// ```
/// use meld::Meld;
///
/// #[derive(Meld)]
/// #[meld(with = meld::replace)]
/// struct Score {
///     last: u32,
///     #[meld(with = |lhs, rhs| *lhs = rhs.max(*lhs))]
///     best: u32,
///     #[meld(skip)]
///     id: u32,
/// }
///
/// let mut score = Score { last: 5, best: 9, id: 1 };
/// score.meld(Score { last: 7, best: 7, id: 2 });
///
/// assert_eq!((score.last, score.best, score.id), (7, 9, 1));
/// ```
///
/// A field whose type does not implement [`Meld`] must select a strategy.
///
/// ```compile_fail,E0277
/// #[derive(meld::Meld)]
/// struct Score {
///     last: u32,
/// }
/// ```
pub use meld_macros::Meld;

/// A type that can be melded with another value of itself.
#[diagnostic::on_unimplemented(
    label = "cannot be melded without a strategy",
    note = "select a strategy with `#[meld(with = ...)]`, or use `#[meld(skip)]`"
)]
pub trait Meld {
    /// Melds another value into this one.
    fn meld(&mut self, other: Self);
}

impl<T> Meld for Option<T> {
    /// Fills the option from `other` if it is [`None`].
    fn meld(&mut self, other: Self) {
        if self.is_none() {
            *self = other;
        }
    }
}

/// Replaces `lhs` if it is unset, meaning equal to its [`Default`].
pub fn unset<T: Default + PartialEq>(lhs: &mut T, rhs: T) {
    if *lhs == T::default() {
        *lhs = rhs;
    }
}

/// Replaces `lhs` unconditionally.
pub fn replace<T>(lhs: &mut T, rhs: T) {
    *lhs = rhs;
}

/// Appends the items of `rhs` to `lhs`.
///
/// Items are added as by [`Extend`], so the values of a map are replaced where
/// both have the same key.
pub fn append<T: Extend<T::Item> + IntoIterator>(lhs: &mut T, rhs: T) {
    lhs.extend(rhs);
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    #[derive(Debug, Default, PartialEq, Meld)]
    struct Inner {
        opt: Option<u8>,
    }

    #[derive(Debug, Default, PartialEq, Meld)]
    struct Outer {
        inner: Inner,
        #[meld(with = meld::unset)]
        flag: bool,
        #[meld(with = |lhs, rhs| *lhs = rhs.max(*lhs))]
        max: u8,
        #[meld(skip)]
        skip: u8,
    }

    #[derive(Debug, PartialEq, Meld)]
    struct Tuple<T>(Option<T>, #[meld(with = meld::append)] Vec<T>);

    #[derive(Debug, PartialEq, Meld)]
    struct Unit;

    #[test]
    fn option_works() {
        for (mut lhs, rhs, res) in [
            (None, None, None),
            (None, Some(2), Some(2)),
            (Some(1), None, Some(1)),
            (Some(1), Some(2), Some(1)),
        ] {
            lhs.meld(rhs);
            assert_eq!(lhs, res);
        }
    }

    #[test]
    fn unset_works() {
        for (mut lhs, rhs, res) in [(0, 0, 0), (0, 2, 2), (1, 0, 1), (1, 2, 1)] {
            unset(&mut lhs, rhs);
            assert_eq!(lhs, res);
        }
    }

    #[test]
    fn replace_works() {
        let mut lhs = 1;
        replace(&mut lhs, 0);
        assert_eq!(lhs, 0);
    }

    #[test]
    fn append_works() {
        let mut lhs = vec![1, 2];
        append(&mut lhs, vec![2, 3]);
        assert_eq!(lhs, [1, 2, 2, 3]);

        let mut lhs = BTreeMap::from([(1, 'a'), (2, 'b')]);
        append(&mut lhs, BTreeMap::from([(2, 'c'), (3, 'd')]));
        assert_eq!(lhs, BTreeMap::from([(1, 'a'), (2, 'c'), (3, 'd')]));
    }

    #[test]
    fn derive_works() {
        let mut lhs = Outer {
            max: 3,
            skip: 4,
            ..Default::default()
        };
        lhs.meld(Outer {
            inner: Inner { opt: Some(1) },
            flag: true,
            max: 2,
            skip: 5,
        });
        assert_eq!(
            lhs,
            Outer {
                inner: Inner { opt: Some(1) },
                flag: true,
                max: 3,
                skip: 4,
            }
        );
    }

    #[test]
    fn derive_tuple_works() {
        let mut lhs = Tuple(None, vec!["a"]);
        lhs.meld(Tuple(Some("b"), vec!["c"]));
        assert_eq!(lhs, Tuple(Some("b"), vec!["a", "c"]));
    }

    #[test]
    fn derive_unit_works() {
        let mut lhs = Unit;
        lhs.meld(Unit);
        assert_eq!(lhs, Unit);
    }
}
