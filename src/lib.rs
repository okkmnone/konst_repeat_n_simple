#![no_std]
#![deny(missing_docs)]

//!
//! This `crate` can repeat the literal N times without heavy-lifting the entire mountain.
//!
//! ## Examples
//!
//! ```rust
//! use konst_repeat_n_simple::repeat_n_simple;
//!
//! const FOOBAR: &'static str = repeat_n_simple!("foobar.", 2);
//!
//! assert_eq!(FOOBAR, "foobar.foobar.");
//!
//! assert_eq!(repeat_n_simple!('#', 5), "#####");
//! assert_eq!(concat!("hello", repeat_n_simple!("##", 5), "world"), "hello##########world");
//!
//! assert_eq!(repeat_n_simple!([].repeat_n(5)), "");
//! assert_eq!(repeat_n_simple!([].repeat_n(5)), repeat_n_simple!([].repeat_n(10)));
//! assert_eq!(concat!(repeat_n_simple!([].repeat_n(5)), "qux"), "qux");
//!
//! assert_eq!(repeat_n_simple!(["`", repeat_n_simple!("###", 2), "."].repeat_n(2)), "`######.`######.");
//! ```

///
/// Repeat the literal N times in a simple way.
///
/// ```
/// use konst_repeat_n_simple::repeat_n_simple;
///
/// assert_eq!(repeat_n_simple!('@', 5), "@@@@@");
/// assert_eq!(concat!("|", repeat_n_simple!("@@", 5), "|"), "|@@@@@@@@@@|");
///
/// assert_eq!(repeat_n_simple!([1, 2,].repeat_n(3)), "121212");
/// assert_eq!(repeat_n_simple!(["ab", "cd"].repeat_n(2)), "abcdabcd");
/// ```
#[macro_export]
macro_rules! repeat_n_simple {
    ($e:expr, 1) => { $e };
    ($e:expr, 2) => { ::core::concat!($e, $e) };
    ($e:expr, 3) => { ::core::concat!($e, $e, $e) };
    ($e:expr, 4) => { ::core::concat!($e, $e, $e, $e) };
    ($e:expr, 5) => { ::core::concat!($e, $e, $e, $e, $e) };
    ($e:expr, 6) => { ::core::concat!($e, $e, $e, $e, $e, $e) };
    ($e:expr, 7) => { ::core::concat!($e, $e, $e, $e, $e, $e, $e) };
    ($e:expr, 8) => { ::core::concat!($e, $e, $e, $e, $e, $e, $e, $e) };
    ($e:expr, 9) => { ::core::concat!($e, $e, $e, $e, $e, $e, $e, $e, $e) };
    ($e:expr, 10) => { ::core::concat!($e, $e, $e, $e, $e, $e, $e, $e, $e, $e) };
    ($e:expr, 11) => { ::core::concat!($e, $e, $e, $e, $e, $e, $e, $e, $e, $e, $e) };
    ($e:expr, 12) => { ::core::concat!($e, $e, $e, $e, $e, $e, $e, $e, $e, $e, $e, $e) };
    ($e:expr, 13) => { ::core::concat!($e, $e, $e, $e, $e, $e, $e, $e, $e, $e, $e, $e, $e) };
    ($e:expr, 14) => { ::core::concat!($e, $e, $e, $e, $e, $e, $e, $e, $e, $e, $e, $e, $e, $e) };
    ($e:expr, 15) => { ::core::concat!($e, $e, $e, $e, $e, $e, $e, $e, $e, $e, $e, $e, $e, $e, $e) };
    ($e:expr, $n:expr) => {
        {
            ::core::debug_assert!($n < $crate::min_n!() || $n > $crate::max_n!(), $crate::error_msg!());
            $crate::error_msg!()
        }
    };
    ([$($e:expr),* $(,)?].repeat_n($n:tt)) => {
        $crate::repeat_n_simple!(::core::concat!($($e),*), $n)
    };
}

/// The minimum value of N.
#[macro_export]
macro_rules! min_n {
    () => {
        1
    };
}

/// The maximum value of N.
#[macro_export]
macro_rules! max_n {
    () => {
        15
    };
}

/// The error message when the input N is out of range.
#[macro_export]
macro_rules! error_msg {
    () => {
        ::core::concat!(
            "This is a simple repeater and does not support arbitrary input, the range of n is [",
            $crate::min_n!(),
            ", ",
            $crate::max_n!(),
            "]."
        )
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(repeat_n_simple!("#", -1), error_msg!());
        assert_eq!(repeat_n_simple!("#", 0), error_msg!());
        assert_eq!(repeat_n_simple!("#", 1), "#");
        assert_eq!(repeat_n_simple!("#", 2), "##");
        assert_eq!(repeat_n_simple!("#", 3), "###");
        assert_eq!(repeat_n_simple!("#", 4), "####");
        assert_eq!(repeat_n_simple!("#", 5), "#####");
        assert_eq!(repeat_n_simple!("#", 6), "######");
        assert_eq!(repeat_n_simple!("#", 7), "#######");
        assert_eq!(repeat_n_simple!("#", 8), "########");
        assert_eq!(repeat_n_simple!("#", 9), "#########");
        assert_eq!(repeat_n_simple!("#", 10), "##########");
        assert_eq!(repeat_n_simple!("#", 11), "###########");
        assert_eq!(repeat_n_simple!("#", 12), "############");
        assert_eq!(repeat_n_simple!("#", 13), "#############");
        assert_eq!(repeat_n_simple!("#", 14), "##############");
        assert_eq!(repeat_n_simple!("#", 15), "###############");
        assert_eq!(repeat_n_simple!("#", 16), error_msg!());
        assert_eq!(repeat_n_simple!("#", 17), error_msg!());
    }
}
