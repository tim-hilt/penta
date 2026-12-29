//! Raw DEFLATE (RFC 1951), as the entries of a zip hold it. Written out
//! instead of pulled in as a crate (ADR-0009). It reads Files that may be
//! damaged or hostile: any malformed input is an [`Error`], never a panic, and
//! the output never grows past the limit the caller names.

use std::fmt;

#[cfg(test)]
mod fixtures;

/// Why a stream did not inflate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// The input ended before the last block did.
    Truncated,
    /// Not valid DEFLATE.
    Corrupt,
    /// It inflates to more than the limit.
    TooLong,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Truncated => "the compressed data ends too early",
            Self::Corrupt => "the compressed data is damaged",
            Self::TooLong => "the data inflates to more than allowed",
        })
    }
}

impl std::error::Error for Error {}

/// Inflates `data`, up to `limit` bytes of output. Bytes after the final block
/// are ignored. Memory follows the output actually produced, so a limit taken
/// from a File's own claim costs nothing until the stream delivers.
pub fn inflate(data: &[u8], limit: usize) -> Result<Vec<u8>, Error> {
    let mut bits = Bits::new(data);
    let mut out = Output::new(data.len(), limit);
    loop {
        let last = bits.take(1)? == 1;
        match bits.take(2)? {
            0 => stored(&mut bits, &mut out)?,
            1 => {
                let (lengths, distances) = fixed_codes();
                block(&mut bits, &mut out, &lengths, &distances)?;
            }
            2 => {
                let (lengths, distances) = dynamic_codes(&mut bits)?;
                block(&mut bits, &mut out, &lengths, &distances)?;
            }
            _ => return Err(Error::Corrupt),
        }
        if last {
            return Ok(out.finish());
        }
    }
}

/// The output so far, in a buffer that is zero-filled ahead of `len`, so that
/// writing a byte is a store rather than a push with a capacity check. It
/// grows by doubling, never past `limit`.
struct Output {
    buffer: Vec<u8>,
    len: usize,
    limit: usize,
}

impl Output {
    fn new(data_len: usize, limit: usize) -> Self {
        // The first guess at the size, from the input and never from the limit.
        let first = limit.min(data_len.saturating_mul(3)).min(1 << 20);
        Self {
            buffer: vec![0; first],
            len: 0,
            limit,
        }
    }

    /// Makes room for `more` bytes after `len`.
    fn reserve(&mut self, more: usize) -> Result<(), Error> {
        let needed = self
            .len
            .checked_add(more)
            .filter(|&needed| needed <= self.limit);
        let needed = needed.ok_or(Error::TooLong)?;
        if needed > self.buffer.len() {
            let doubled = self.buffer.len().saturating_mul(2).max(4096);
            self.buffer.resize(doubled.max(needed).min(self.limit), 0);
        }
        Ok(())
    }

    #[inline(always)]
    fn push(&mut self, byte: u8) -> Result<(), Error> {
        if self.len == self.buffer.len() {
            self.reserve(1)?;
        }
        self.buffer[self.len] = byte;
        self.len += 1;
        Ok(())
    }

    /// Appends `length` bytes from `distance` back, which may overlap what it
    /// appends: the copy then repeats the last `distance` bytes.
    #[inline(always)]
    fn copy(&mut self, distance: usize, length: usize) -> Result<(), Error> {
        if distance > self.len {
            return Err(Error::Corrupt);
        }
        if length > self.buffer.len() - self.len {
            self.reserve(length)?;
        }
        let start = self.len - distance;
        if distance >= length && length >= 12 {
            self.buffer.copy_within(start..start + length, self.len);
        } else {
            for from in start..start + length {
                self.buffer[self.len] = self.buffer[from];
                self.len += 1;
            }
            return Ok(());
        }
        self.len += length;
        Ok(())
    }

    fn append(&mut self, bytes: &[u8]) -> Result<(), Error> {
        self.reserve(bytes.len())?;
        self.buffer[self.len..self.len + bytes.len()].copy_from_slice(bytes);
        self.len += bytes.len();
        Ok(())
    }

    fn finish(mut self) -> Vec<u8> {
        self.buffer.truncate(self.len);
        self.buffer
    }
}

/// Bits are read least significant first, through a 64-bit buffer.
struct Bits<'a> {
    data: &'a [u8],
    next: usize,
    buffer: u64,
    /// How many low bits of `buffer` are input.
    count: u32,
}

impl<'a> Bits<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            next: 0,
            buffer: 0,
            count: 0,
        }
    }

    /// Tops the buffer up to at least 56 bits, or to the end of the input.
    fn refill(&mut self) {
        if let Some(word) = self.data.get(self.next..self.next + 8) {
            let word = u64::from_le_bytes(word.try_into().unwrap_or_default());
            self.buffer |= word << self.count;
            self.next += ((63 - self.count) >> 3) as usize;
            self.count |= 56;
        } else {
            while self.count <= 56 && self.next < self.data.len() {
                self.buffer |= u64::from(self.data[self.next]) << self.count;
                self.next += 1;
                self.count += 8;
            }
        }
    }

    /// The next `n <= 16` bits as a number.
    #[inline(always)]
    fn take(&mut self, n: u32) -> Result<u32, Error> {
        if self.count < n {
            self.refill();
            if self.count < n {
                return Err(Error::Truncated);
            }
        }
        let value = (self.buffer & ((1 << n) - 1)) as u32;
        self.buffer >>= n;
        self.count -= n;
        Ok(value)
    }

    /// The next symbol of `code`.
    #[inline(always)]
    fn symbol(&mut self, code: &Code) -> Result<usize, Error> {
        if self.count < MAX_BITS {
            self.refill();
        }
        let entry = code.fast[(self.buffer & FAST_MASK) as usize];
        let (length, symbol) = if entry != 0 {
            (u32::from(entry & 15), usize::from(entry >> 4))
        } else {
            code.slow(self.buffer, self.count)?
        };
        if length > self.count {
            return Err(Error::Truncated);
        }
        self.buffer >>= length;
        self.count -= length;
        Ok(symbol)
    }

    /// Gives back the buffered whole bytes, after a stored block's header
    /// lined the reader up with a byte.
    fn rewind_to_bytes(&mut self) {
        self.next -= (self.count / 8) as usize;
        self.buffer = 0;
        self.count = 0;
    }
}

const MAX_BITS: u32 = 15;
/// Codes up to this long are found with one table lookup.
const FAST_BITS: u32 = 10;
const FAST_MASK: u64 = (1 << FAST_BITS) - 1;

/// A canonical Huffman code, decoded by table: `fast` is indexed by the next
/// `FAST_BITS` bits of input, each entry `symbol << 4 | length`, or 0 for the
/// longer codes, which `slow` walks length by length.
struct Code {
    fast: [u16; 1 << FAST_BITS],
    /// How many codes there are of each length.
    count: [u16; MAX_BITS as usize + 1],
    /// The symbols with a code, ordered by length, then by value.
    symbols: [u16; 288],
}

impl Code {
    /// The code for symbols with these code lengths (0: no code). A code that
    /// has more codes than bits allow is refused, and so is one with gaps,
    /// except the lone one-bit code that distances may be reduced to.
    fn new(lengths: &[u8]) -> Result<Self, Error> {
        let mut code = Self {
            fast: [0; 1 << FAST_BITS],
            count: [0; 16],
            symbols: [0; 288],
        };
        for &length in lengths {
            code.count[usize::from(length)] += 1;
        }
        let used = lengths.len() as u16 - code.count[0];
        code.count[0] = 0;
        let mut left = 1i32;
        for length in 1..=MAX_BITS as usize {
            left = (left << 1) - i32::from(code.count[length]);
            if left < 0 {
                return Err(Error::Corrupt);
            }
        }
        if left > 0 && used > 0 && !(used == 1 && code.count[1] == 1) {
            return Err(Error::Corrupt);
        }

        // Where each length's symbols start, and its first canonical code.
        let (mut offset, mut first) = ([0u16; 17], [0u32; 17]);
        for length in 1..=MAX_BITS as usize {
            offset[length + 1] = offset[length] + code.count[length];
            first[length + 1] = (first[length] + u32::from(code.count[length])) << 1;
        }
        for (symbol, &length) in lengths.iter().enumerate() {
            let length = usize::from(length);
            if length == 0 {
                continue;
            }
            code.symbols[usize::from(offset[length])] = symbol as u16;
            offset[length] += 1;
            if length as u32 <= FAST_BITS {
                // Input arrives low bit first, so the code is stored reversed
                // and repeated for every setting of the bits after it.
                let reversed = first[length].reverse_bits() >> (32 - length);
                let entry = (symbol as u16) << 4 | length as u16;
                for slot in (reversed as usize..1 << FAST_BITS).step_by(1 << length) {
                    code.fast[slot] = entry;
                }
            }
            first[length] += 1;
        }
        Ok(code)
    }

    /// Finds a code longer than `FAST_BITS` (or no code at all) in the low
    /// `available` bits of `buffer`, one length at a time. Returns its length
    /// and symbol.
    fn slow(&self, buffer: u64, available: u32) -> Result<(u32, usize), Error> {
        let (mut code, mut first, mut index) = (0i32, 0i32, 0i32);
        for length in 1..=MAX_BITS {
            if length > available {
                return Err(Error::Truncated);
            }
            code |= ((buffer >> (length - 1)) & 1) as i32;
            let count = i32::from(self.count[length as usize]);
            if code - count < first {
                let symbol = self.symbols[(index + code - first) as usize];
                return Ok((length, usize::from(symbol)));
            }
            index += count;
            first = (first + count) << 1;
            code <<= 1;
        }
        Err(Error::Corrupt)
    }
}

/// The literal/length and distance codes of a fixed block.
fn fixed_codes() -> (Code, Code) {
    let mut lengths = [8u8; 288];
    lengths[144..256].fill(9);
    lengths[256..280].fill(7);
    // Both are complete by construction.
    (
        Code::new(&lengths).expect("complete by construction"),
        Code::new(&[5; 32]).expect("complete by construction"),
    )
}

/// Reads the literal/length and distance codes that open a dynamic block.
fn dynamic_codes(bits: &mut Bits) -> Result<(Code, Code), Error> {
    const ORDER: [usize; 19] = [
        16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15,
    ];
    let literals = bits.take(5)? as usize + 257;
    let distances = bits.take(5)? as usize + 1;
    let header = bits.take(4)? as usize + 4;
    if literals > 286 || distances > 30 {
        return Err(Error::Corrupt);
    }
    let mut header_lengths = [0u8; 19];
    for &slot in &ORDER[..header] {
        header_lengths[slot] = bits.take(3)? as u8;
    }
    let header_code = Code::new(&header_lengths)?;

    let total = literals + distances;
    let mut lengths = [0u8; 286 + 30];
    let mut at = 0;
    while at < total {
        let symbol = bits.symbol(&header_code)?;
        let (value, repeat) = match symbol {
            0..=15 => (symbol as u8, 1),
            16 => match at.checked_sub(1) {
                Some(previous) => (lengths[previous], 3 + bits.take(2)? as usize),
                None => return Err(Error::Corrupt),
            },
            17 => (0, 3 + bits.take(3)? as usize),
            _ => (0, 11 + bits.take(7)? as usize),
        };
        if at + repeat > total {
            return Err(Error::Corrupt);
        }
        lengths[at..at + repeat].fill(value);
        at += repeat;
    }
    if lengths[256] == 0 {
        return Err(Error::Corrupt); // no way to end the block
    }
    Ok((
        Code::new(&lengths[..literals])?,
        Code::new(&lengths[literals..total])?,
    ))
}

/// Copies a stored block.
fn stored(bits: &mut Bits, out: &mut Output) -> Result<(), Error> {
    bits.take(bits.count % 8)?; // the rest of the byte
    let length = bits.take(16)? as usize;
    if bits.take(16)? as usize != !length & 0xFFFF {
        return Err(Error::Corrupt);
    }
    bits.rewind_to_bytes();
    let bytes = bits
        .data
        .get(bits.next..bits.next + length)
        .ok_or(Error::Truncated)?;
    out.append(bytes)?;
    bits.next += length;
    Ok(())
}

const LENGTH_BASE: [u16; 29] = [
    3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131,
    163, 195, 227, 258,
];
const LENGTH_EXTRA: [u8; 29] = [
    0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0,
];
const DISTANCE_BASE: [u16; 30] = [
    1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537,
    2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577,
];
const DISTANCE_EXTRA: [u8; 30] = [
    0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13,
    13,
];

/// Decodes the literals and copies of a compressed block, up to its end code.
fn block(
    bits: &mut Bits,
    out: &mut Output,
    literals: &Code,
    distances: &Code,
) -> Result<(), Error> {
    loop {
        let symbol = bits.symbol(literals)?;
        if symbol < 256 {
            out.push(symbol as u8)?;
            continue;
        }
        if symbol == 256 {
            return Ok(());
        }
        let length_index = symbol - 257;
        if length_index >= LENGTH_BASE.len() {
            return Err(Error::Corrupt);
        }
        let length = usize::from(LENGTH_BASE[length_index])
            + bits.take(u32::from(LENGTH_EXTRA[length_index]))? as usize;
        let distance_index = bits.symbol(distances)?;
        if distance_index >= DISTANCE_BASE.len() {
            return Err(Error::Corrupt);
        }
        let distance = usize::from(DISTANCE_BASE[distance_index])
            + bits.take(u32::from(DISTANCE_EXTRA[distance_index]))? as usize;
        out.copy(distance, length)?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(text: &str) -> Vec<u8> {
        (0..text.len())
            .step_by(2)
            .map(|at| u8::from_str_radix(&text[at..at + 2], 16).unwrap())
            .collect()
    }

    const NEVER: usize = 1 << 30;

    /// Words in pseudo-random order, as the fixtures were made from.
    fn prose(words: usize) -> Vec<u8> {
        const VOCABULARY: [&str; 48] = [
            "the", "of", "and", "a", "to", "in", "is", "you", "that", "it", "he", "was", "for",
            "on", "are", "as", "with", "his", "they", "at", "be", "this", "from", "I", "have",
            "or", "by", "one", "had", "not", "but", "what", "all", "were", "when", "we", "there",
            "can", "an", "your", "which", "their", "said", "if", "do", "will", "each", "about",
        ];
        let mut state = 7u64;
        let mut text = Vec::new();
        for word in 0..words {
            state = (state * 1103515245 + 12345) & 0x7fff_ffff;
            if word > 0 {
                text.push(b' ');
            }
            text.extend(VOCABULARY[(state >> 16) as usize % 48].bytes());
        }
        text
    }

    fn sentence() -> Vec<u8> {
        let text =
            "the quick brown fox jumps over the lazy dog; \u{e9}t\u{e9} caf\u{e9} na\u{ef}ve. ";
        let mut all = text.repeat(3).into_bytes();
        all.extend(b"pack my box with five dozen liquor jugs. ");
        all.repeat(6)
    }

    /// Every stream of `fixtures`, and what it inflates to.
    fn streams() -> Vec<(Vec<u8>, Vec<u8>)> {
        let multi = [
            b"first part, first part, first part. ".to_vec(),
            prose(900)[..300].to_vec(),
        ]
        .concat();
        let overlap = [b"abc".repeat(100), b"xyz".to_vec()].concat();
        vec![
            (hex(fixtures::STORED), b"stored block".to_vec()),
            (hex(fixtures::FIXED), b"fixed fixed fixed fixed!".to_vec()),
            (hex(fixtures::RUN), vec![b'a'; 1000]),
            (hex(fixtures::OVERLAP), overlap),
            (hex(fixtures::DYNAMIC), sentence()),
            (hex(fixtures::PROSE), prose(900)),
            (hex(fixtures::MULTI), multi),
        ]
    }

    #[test]
    fn inflates_every_kind_of_block() {
        for (compressed, expected) in streams() {
            assert_eq!(inflate(&compressed, NEVER).unwrap(), expected);
        }
    }

    #[test]
    fn the_output_may_be_exactly_the_limit_but_no_more() {
        for (compressed, expected) in streams() {
            assert_eq!(inflate(&compressed, expected.len()).unwrap(), expected);
            assert_eq!(
                inflate(&compressed, expected.len() - 1),
                Err(Error::TooLong)
            );
        }
        assert_eq!(inflate(&hex(fixtures::RUN), 0), Err(Error::TooLong));
    }

    #[test]
    fn a_huge_claim_allocates_only_what_the_stream_makes() {
        let out = inflate(&hex(fixtures::FIXED), usize::MAX).unwrap();
        assert!(out.capacity() < 1 << 20);
    }

    #[test]
    fn data_after_the_last_block_is_ignored() {
        let (mut compressed, expected) = streams().remove(2);
        compressed.extend(b"trailing");
        assert_eq!(inflate(&compressed, NEVER).unwrap(), expected);
    }

    #[test]
    fn every_truncation_is_an_error() {
        for (compressed, _) in streams() {
            for end in 0..compressed.len() {
                assert!(
                    inflate(&compressed[..end], NEVER).is_err(),
                    "{end} of {}",
                    compressed.len()
                );
            }
        }
    }

    #[test]
    fn corruption_never_panics_and_never_passes_the_limit() {
        let mut state = 0x2545_f491_4f6c_dd1du64;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        for (compressed, expected) in streams() {
            for _ in 0..3000 {
                let mut damaged = compressed.clone();
                for _ in 0..1 + next() % 3 {
                    let at = next() as usize % damaged.len();
                    damaged[at] = if next() % 2 == 0 {
                        damaged[at] ^ 1 << (next() % 8)
                    } else {
                        next() as u8
                    };
                }
                if let Ok(out) = inflate(&damaged, expected.len() * 2) {
                    assert!(out.len() <= expected.len() * 2);
                }
            }
        }
    }

    #[test]
    fn every_byte_pair_of_garbage_is_handled() {
        for first in 0..=255u8 {
            for second in [0, 0x55, 0xAA, 0xFF] {
                let _ = inflate(&[first, second, first, second, 0, 0], 1000);
            }
        }
    }

    #[test]
    fn refuses_a_reserved_block_type() {
        assert_eq!(inflate(&[0b111], NEVER), Err(Error::Corrupt));
    }

    #[test]
    fn refuses_a_stored_block_whose_length_check_fails() {
        assert_eq!(
            inflate(&[1, 3, 0, 0, 0, 1, 2, 3], NEVER),
            Err(Error::Corrupt)
        );
    }

    /// Writes a stream bit by bit: numbers low bit first, Huffman codes high bit first.
    #[derive(Default)]
    struct Writer {
        bytes: Vec<u8>,
        used: u32,
    }

    impl Writer {
        fn bit(&mut self, bit: u32) -> &mut Self {
            if self.used.is_multiple_of(8) {
                self.bytes.push(0);
            }
            *self.bytes.last_mut().unwrap() |= (bit as u8) << (self.used % 8);
            self.used += 1;
            self
        }

        fn number(&mut self, value: u32, bits: u32) -> &mut Self {
            (0..bits).for_each(|at| {
                self.bit(value >> at & 1);
            });
            self
        }

        fn code(&mut self, value: u32, bits: u32) -> &mut Self {
            (0..bits).rev().for_each(|at| {
                self.bit(value >> at & 1);
            });
            self
        }
    }

    #[test]
    fn refuses_a_copy_from_before_the_start() {
        // A fixed block: length 3 (code 257), distance 1, with no output yet.
        let mut stream = Writer::default();
        stream.number(1, 1).number(1, 2).code(1, 7).code(0, 5);
        assert_eq!(inflate(&stream.bytes, NEVER), Err(Error::Corrupt));
    }

    #[test]
    fn refuses_distance_codes_that_do_not_exist() {
        // A fixed block: the literal `a`, then length 3 with distance code 30.
        let mut stream = Writer::default();
        stream
            .number(1, 1)
            .number(1, 2)
            .code(0x30 + u32::from(b'a'), 8)
            .code(1, 7)
            .code(30, 5);
        assert_eq!(inflate(&stream.bytes, NEVER), Err(Error::Corrupt));
    }

    #[test]
    fn refuses_length_codes_that_do_not_exist() {
        // A fixed block: the literal `a`, then length code 286.
        let mut stream = Writer::default();
        stream
            .number(1, 1)
            .number(1, 2)
            .code(0x30 + u32::from(b'a'), 8)
            .code(0xC0 + 6, 8);
        assert_eq!(inflate(&stream.bytes, NEVER), Err(Error::Corrupt));
    }

    /// A dynamic block's header, whose code for code lengths has `lengths` in
    /// the order the format sends them (16, 17, 18, 0).
    fn dynamic_header(lengths: [u32; 4]) -> Vec<u8> {
        let mut stream = Writer::default();
        stream
            .number(1, 1)
            .number(2, 2)
            .number(0, 5)
            .number(0, 5)
            .number(0, 4);
        lengths.iter().for_each(|&length| {
            stream.number(length, 3);
        });
        stream.number(0, 16);
        stream.bytes
    }

    #[test]
    fn refuses_oversubscribed_codes() {
        // Four codes of one bit.
        assert_eq!(
            inflate(&dynamic_header([1, 1, 1, 1]), NEVER),
            Err(Error::Corrupt)
        );
    }

    #[test]
    fn refuses_incomplete_codes() {
        // One code of two bits leaves half the space unused.
        assert_eq!(
            inflate(&dynamic_header([2, 0, 0, 0]), NEVER),
            Err(Error::Corrupt)
        );
    }

    #[test]
    fn refuses_a_repeat_with_nothing_to_repeat() {
        // Code 16 ("repeat the last length") is the first symbol; 16 and 17 share one bit.
        let mut stream = Writer::default();
        stream
            .number(1, 1)
            .number(2, 2)
            .number(0, 5)
            .number(0, 5)
            .number(0, 4);
        [1, 1, 0, 0].iter().for_each(|&length| {
            stream.number(length, 3);
        });
        stream.code(0, 1).number(0, 2).number(0, 16);
        assert_eq!(inflate(&stream.bytes, NEVER), Err(Error::Corrupt));
    }
}
