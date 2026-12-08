use std::ops::{Add, Neg, Shl};

/// An error encountered while parsing bytes with a [`ByteParser`].
#[derive(Debug, Clone)]
pub enum ParseError {
    UnexpectedBytes {
        expected: Box<[u8]>,
        found: Box<[u8]>,
    },
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ByteParser: ")?;

        match self {
            Self::UnexpectedBytes { expected, found } => {
                write!(
                    f,
                    "expected {}, found {}",
                    ByteStringFormatter(expected),
                    ByteStringFormatter(found)
                )
            }
        }
    }
}

impl std::error::Error for ParseError {}

struct ByteStringFormatter<'a>(&'a [u8]);

impl std::fmt::Display for ByteStringFormatter<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "b\"")?;

        for byte in self.0 {
            write!(f, "{}", (*byte as char).escape_default())?;
        }

        write!(f, "\"")
    }
}

/// A saved input position that can be reused with [`ByteParser::restore`].
pub struct ByteParserCheckpoint<'src> {
    bytes: &'src [u8],
}

/// A cursor over borrowed input that parses bytes from left to right.
pub struct ByteParser<'src> {
    bytes: &'src [u8],
}

macro_rules! apply_sequence {
    ($name:ident, $($f:ident: $t:ident),+) => {
        /// Calls each function in order on the same parser and returns its results as a tuple.
        /// A function returning `None` or `Err` does not skip the remaining calls or undo input consumption.
        #[inline(always)]
        #[allow(clippy::too_many_arguments)]
        pub fn $name<$($t),+>(
            &mut self,
            $($f: impl FnMut(&mut Self) -> $t),+
        ) -> ($($t),+) {
            ($(self.apply($f)),+)
        }
    };
}

impl<'src> From<&'src str> for ByteParser<'src> {
    /// Starts a parser at the first byte of `value` without copying the input.
    #[inline(always)]
    fn from(value: &'src str) -> Self {
        Self {
            bytes: value.as_bytes(),
        }
    }
}

impl<'src> ByteParser<'src> {
    /// Returns `true` if no input bytes remain.
    #[inline(always)]
    pub fn is_empty(&self) -> bool {
        self.bytes.is_empty()
    }

    /// Saves the current input position without advancing the parser.
    #[inline(always)]
    pub fn checkpoint(&self) -> ByteParserCheckpoint<'src> {
        ByteParserCheckpoint { bytes: self.bytes }
    }

    /// Resumes parsing at the position saved in `checkpoint`.
    #[inline(always)]
    pub fn restore(&mut self, checkpoint: &ByteParserCheckpoint<'src>) {
        self.bytes = checkpoint.bytes;
    }

    /// Passes the remaining input slice to `func` and returns its result.
    /// Assigning a new slice through the reference changes where parsing resumes.
    #[inline(always)]
    pub fn raw<T>(&mut self, mut func: impl FnMut(&mut &[u8]) -> T) -> T {
        func(&mut self.bytes)
    }

    /// Calls `func` with this parser and returns its result, keeping any cursor changes.
    #[inline(always)]
    pub fn apply<T>(&mut self, mut func: impl FnMut(&mut Self) -> T) -> T {
        func(self)
    }

    apply_sequence!(apply2, f1: T1, f2: T2);
    apply_sequence!(apply3, f1: T1, f2: T2, f3: T3);
    apply_sequence!(apply4, f1: T1, f2: T2, f3: T3, f4: T4);
    apply_sequence!(apply5, f1: T1, f2: T2, f3: T3, f4: T4, f5: T5);
    apply_sequence!(apply6, f1: T1, f2: T2, f3: T3, f4: T4, f5: T5, f6: T6);
    apply_sequence!(apply7, f1: T1, f2: T2, f3: T3, f4: T4, f5: T5, f6: T6, f7: T7);
    apply_sequence!(apply8, f1: T1, f2: T2, f3: T3, f4: T4, f5: T5, f6: T6, f7: T7, f8: T8);

    /// Consumes `pattern` and returns `true` if it matches the start of the remaining input.
    /// A mismatch returns `false` without advancing the parser.
    #[inline(always)]
    pub fn consume(&mut self, pattern: &[u8]) -> bool {
        if let Some(rest) = self.bytes.strip_prefix(pattern) {
            self.bytes = rest;
            true
        } else {
            false
        }
    }

    /// Consumes `pattern` if it matches the start of the remaining input.
    ///
    /// # Errors
    ///
    /// Returns [`ParseError::UnexpectedBytes`] on a mismatch, leaving the input untouched.
    #[inline(always)]
    pub fn try_consume(&mut self, pattern: &[u8]) -> Result<(), ParseError> {
        if self.consume(pattern) {
            Ok(())
        } else {
            let expected = pattern.to_owned().into_boxed_slice();
            let found = self.bytes[..expected.len().min(self.bytes.len())]
                .to_owned()
                .into_boxed_slice();

            Err(ParseError::UnexpectedBytes { expected, found })
        }
    }

    /// Starting with `init`, calls `do_fn` on the accumulator for each leading byte
    /// that satisfies `while_fn`. The first nonmatching byte is left unread.
    ///
    /// Calls `accept_fn` even if no bytes matched. If it accepts the accumulator,
    /// consumes the matched bytes and returns `Some(accumulator)`; otherwise
    /// returns `None` without advancing the parser.
    #[inline(always)]
    pub fn read<T>(
        &mut self,
        mut init: T,
        while_fn: impl Fn(u8) -> bool,
        do_fn: impl Fn(&mut T, u8),
        accept_fn: impl FnOnce(&T) -> bool,
    ) -> Option<T> {
        let mut bytes = self.bytes;

        while let Some((&byte, rest)) = bytes.split_first()
            && while_fn(byte)
        {
            do_fn(&mut init, byte);
            bytes = rest;
        }

        if accept_fn(&init) {
            self.bytes = bytes;
            Some(init)
        } else {
            None
        }
    }

    /// Consumes the leading ASCII decimal digits and returns their value.
    /// Returns `None` without advancing if the input does not start with a digit.
    /// The caller must ensure the value fits in `T`; overflow is not reported as `None`.
    #[inline(always)]
    pub fn number_unsigned<
        T: From<u8> + Clone + Copy + Shl<usize, Output = T> + Add<T, Output = T>,
    >(
        &mut self,
    ) -> Option<T> {
        let mut bytes = self.bytes;
        let mut n = T::from(0);

        while let Some((&byte, rest)) = bytes.split_first()
            && byte.is_ascii_digit()
        {
            n = (n << 1) + (n << 3) + T::from(byte - b'0');
            bytes = rest;
        }

        if bytes.len() < self.bytes.len() {
            self.bytes = bytes;
            Some(n)
        } else {
            None
        }
    }

    /// Consumes an optional `+` or `-` followed by ASCII decimal digits and returns
    /// the signed value. If there are no digits, returns `None` without consuming the sign.
    /// The magnitude must fit in `T` before the sign is applied.
    #[inline(always)]
    pub fn number_signed<
        T: From<u8> + Clone + Copy + Shl<usize, Output = T> + Add<T, Output = T> + Neg<Output = T>,
    >(
        &mut self,
    ) -> Option<T> {
        let start = self.bytes;

        let neg = match self.bytes {
            [b'-', rest @ ..] => {
                self.bytes = rest;
                true
            }
            [b'+', rest @ ..] => {
                self.bytes = rest;
                false
            }
            _ => false,
        };

        if let Some(num) = self.number_unsigned::<T>() {
            Some(if neg { num.neg() } else { num })
        } else {
            self.bytes = start;
            None
        }
    }
}
