//! Consistent Overhead Byte Stuffing—Reduced (COBS/R)
//!
//! This module contains functions for a variant of COBS, called COBS/R. Its purpose is to save one
//! byte from the encoded form in some cases. Plain COBS encoding always has a +1 byte encoding
//! overhead. See the references for details. COBS/R can often avoid the +1 byte, which can be a
//! useful savings if it is mostly small messages that are being encoded.
//!
//! In plain COBS, the last length code byte in the message has some inherent redundancy: if it is
//! greater than the number of remaining bytes, this is detected as an error.
//!
//! In COBS/R, instead we opportunistically replace the final length code byte with the final data
//! byte, whenever the value of the final data byte is greater than or equal to what the final
//! length value would normally be. This variation can be unambiguously decoded: the decoder
//! notices that the length code is greater than the number of remaining bytes.
//!
//! ### Examples
//!
//! The byte values in the examples are in hex.
//!
//! #### First example
//!
//! Input:
//!
//! > 2F A2 00 92 73 02
//!
//! This example is encoded the same in COBS and COBS/R. Encoded (length code bytes are
//! highlighted):
//!
//! > **03** 2F A2 **04** 92 73 02
//!
//! #### Second example
//!
//! The second example is almost the same, except the final data byte value is greater than what
//! the length byte would be.
//!
//! Input:
//!
//! > 2F A2 00 92 73 26
//!
//! Encoded in plain COBS (length code bytes are highlighted):
//!
//! > **03** 2F A2 **04** 92 73 26
//!
//! Encoded in COBS/R:
//!
//! > **03** 2F A2 **26** 92 73
//!
//! Because the last data byte (`26`) is greater than the usual length code (`04`), the last data
//! byte can be inserted in place of the length code, and removed from the end of the sequence.
//! This avoids the usual +1 byte overhead of the COBS encoding.
//!
//! The decoder detects this variation on the encoding simply by detecting that the length code is
//! greater than the number of remaining bytes. That situation would be a decoding error in regular
//! COBS, but in COBS/R it is used to save one byte in the encoded message.

use crate::{CobsWrite, Error, Result};

/// Calculate the minimum possible COBS/R encoded output size, for a given size of input data.
pub const fn encode_min_output_size(input_len: usize) -> usize {
    if input_len == 0 {
        1
    } else {
        input_len
    }
}

/// Calculate the maximum possible COBS/R encoded output size, for a given size of input data.
pub const fn encode_max_output_size(input_len: usize) -> usize {
    if input_len == 0 {
        1
    } else if input_len >= usize::MAX - 253 {
        usize::MAX
    } else {
        let increase = (input_len + 253) / 254;
        if input_len >= usize::MAX - increase {
            usize::MAX
        } else {
            input_len + increase
        }
    }
}

/// Calculate the minimum possible decoded output size, for a given size of COBS-encoded input.
///
/// Worst-case is for decoding output from a naive COBS encoder. So, same as for COBS decoding.
pub const fn decode_min_output_size(input_len: usize) -> usize {
    if input_len >= 1 {
        let increase = (input_len - 1) / 255;
        input_len - 1 - increase
    } else {
        0
    }
}

/// Calculate the maximum possible decoded output size, for a given size of COBS/R-encoded input.
pub const fn decode_max_output_size(input_len: usize) -> usize {
    input_len
}

/// Encode data into COBS/R encoded form, writing output to the given [`CobsWrite`] sink.
///
/// The output data is COBS/R-encoded, containing no zero-bytes.
///
/// Output is only ever appended to `out`, so any append-only sink can be used: a `&mut [u8]`
/// cursor, a `Vec<u8>`, or a user-defined container implementing [`CobsWrite`].
///
/// Errors returned by `out` are passed on to the caller. In that case, `out` may hold a partial
/// encoding. For a `&mut [u8]` sink, the following error could be returned:
///
/// * [`Error::OutputBufferTooSmall`]
///
/// Example:
///
///     let mut cobs_buf = [0x55_u8; 1000];
///     let mut out: &mut [u8] = &mut cobs_buf;
///     let data = b"ABC\0ghij\0xyz";
///     cobs2::cobsr::encode_to(&mut out, data).unwrap();
///     let unused_len = out.len();
///     let used_len = cobs_buf.len() - unused_len;
///     assert_eq!(&cobs_buf[..used_len], b"\x04ABC\x05ghijzxy");
///
///     # #[cfg(feature = "alloc")] {
///     let mut cobs_vec = Vec::new();
///     cobs2::cobsr::encode_to(&mut cobs_vec, data).unwrap();
///     assert_eq!(cobs_vec, b"\x04ABC\x05ghijzxy");
///     # }
///
pub fn encode_to<W>(out: &mut W, mut in_buf: &[u8]) -> Result<()>
where
    W: CobsWrite + ?Sized,
{
    // Each COBS block is a code byte followed by up to 254 non-zero data bytes. Because the
    // whole input is available, find each block's length before writing it, so the code byte
    // can be written first, without needing to go back and patch it.
    loop {
        let limit = core::cmp::min(in_buf.len(), 0xFE);
        match in_buf[..limit].iter().position(|&x| x == 0) {
            Some(run_len) => {
                // Block ends with an (implied) zero, which is consumed.
                out.write_bytes(&[run_len as u8 + 1])?;
                out.write_bytes(&in_buf[..run_len])?;
                in_buf = &in_buf[run_len + 1..];
            }
            None => {
                let run = &in_buf[..limit];
                let code = limit as u8 + 1;
                in_buf = &in_buf[limit..];
                // A short block, or the end of the input, is the end of the encoding.
                // Otherwise, it was a maximum-length 0xFF block, which has no implied zero.
                let is_final = limit < 0xFE || in_buf.is_empty();
                if is_final {
                    // COBS/R: if the final data byte is at least the final length code, the
                    // final data byte replaces the length code, and is moved to its place.
                    if let Some((&last_value, run_head)) = run.split_last() {
                        if last_value >= code {
                            out.write_bytes(&[last_value])?;
                            return out.write_bytes(run_head);
                        }
                    }
                }
                out.write_bytes(&[code])?;
                out.write_bytes(run)?;
                if is_final {
                    return Ok(());
                }
            }
        }
    }
}

/// Encode data into COBS/R encoded form, writing output to the given output buffer.
///
/// The output data is COBS/R-encoded, containing no zero-bytes.
///
/// The caller must provide a reference to a suitably-sized output buffer.
/// [`encode_max_output_size()`] calculates the required output buffer size, for a given input
/// size.
///
/// The return value is a [`Result`] that in the [`Ok`] case is a slice of the valid data in the
/// output buffer.
///
/// The following errors could be returned:
///
/// * [`Error::OutputBufferTooSmall`]
///
/// See also [`encode_to()`], which can write to other types of output.
///
/// Example:
///
///     let mut cobs_buf = [0x55_u8; 1000];
///     let data = b"ABC\0ghij\0xyz";
///     let data_cobs = cobs2::cobsr::encode_array(&mut cobs_buf, data);
///     assert_eq!(data_cobs.unwrap(), b"\x04ABC\x05ghijzxy");
///
pub fn encode_array<'a>(out_buf: &'a mut [u8], in_buf: &[u8]) -> Result<&'a [u8]> {
    let out_len = out_buf.len();
    let mut out: &mut [u8] = &mut *out_buf;
    encode_to(&mut out, in_buf)?;
    let used_len = out_len - out.len();
    Ok(&out_buf[..used_len])
}

/// Encode data into COBS/R encoded form, returning output as a vector of `u8`.
///
/// The output data is COBS/R-encoded, containing no zero-bytes.
///
/// The return value is a [`Result`] that in the [`Ok`] case is a vector of `u8`.
///
///     let data = b"ABC\0ghij\0xyz";
///     let data_cobs = cobs2::cobsr::encode_vector(data);
///     assert_eq!(data_cobs.unwrap(), b"\x04ABC\x05ghijzxy");
///
#[cfg(feature = "alloc")]
pub fn encode_vector(in_buf: &[u8]) -> Result<alloc::vec::Vec<u8>> {
    let mut out_vec = alloc::vec::Vec::<u8>::with_capacity(encode_max_output_size(in_buf.len()));
    encode_to(&mut out_vec, in_buf)?;
    Ok(out_vec)
}

struct EncodeIterator<I>
where
    I: Iterator<Item = u8>,
{
    in_iter: I,
    in_lookahead: Option<Option<u8>>,
    eof: bool,
    last_run_0xff: bool,
    hold_write_i: u8,
    hold_read_i: u8,
    hold_buf: [u8; 255],
}

impl<I> EncodeIterator<I>
where
    I: Iterator<Item = u8>,
{
    fn new(i: I) -> EncodeIterator<I> {
        return EncodeIterator {
            in_iter: i,
            in_lookahead: None,
            eof: false,
            last_run_0xff: false,
            hold_write_i: 0,
            hold_read_i: 0,
            hold_buf: [1; 255],
        };
    }
}

impl<I> Iterator for EncodeIterator<I>
where
    I: Iterator<Item = u8>,
{
    type Item = u8;

    fn next(&mut self) -> Option<Self::Item> {
        let mut last_byte: u8 = 0;

        if self.hold_write_i != 0 {
            if self.hold_read_i < self.hold_write_i {
                let byte_val = self.hold_buf[self.hold_read_i as usize];
                self.hold_read_i += 1;
                return Some(byte_val);
            } else {
                self.hold_read_i = 0;
                self.hold_write_i = 0;
                // else drop through to loop below.
            }
        }
        if self.eof {
            return None;
        }
        loop {
            if self.hold_write_i == 0xFE {
                self.last_run_0xff = true;
                let in_iter_next = self.in_iter.next();
                if in_iter_next.is_none() {
                    self.eof = true;
                    if last_byte >= 0xFF {
                        self.hold_write_i -= 1;
                    }
                }
                self.in_lookahead = Some(in_iter_next);
                return Some(0xFF);
            } else {
                let in_iter_next = if self.in_lookahead.is_some() {
                    self.in_lookahead.take().unwrap()
                } else {
                    self.in_iter.next()
                };
                let byte_val = in_iter_next.unwrap_or_else(|| {
                    self.eof = true;
                    0
                });
                if self.last_run_0xff {
                    self.last_run_0xff = false;
                    if self.eof {
                        return None;
                    }
                }
                if byte_val == 0 {
                    let run_len = self.hold_write_i + 1;
                    let count_byte = if self.eof && self.hold_write_i > 0 && last_byte >= run_len {
                        self.hold_write_i -= 1;
                        last_byte
                    } else {
                        run_len
                    };
                    return Some(count_byte);
                } else {
                    last_byte = byte_val;
                    self.hold_buf[self.hold_write_i as usize] = byte_val;
                    self.hold_write_i += 1;
                }
            }
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        // Input bytes already read and held, waiting to be output.
        let held = if self.hold_write_i != 0 {
            (self.hold_write_i - self.hold_read_i) as usize
        } else {
            0
        };
        if self.eof {
            return (held, Some(held));
        }
        let (in_lower, in_upper) = self.in_iter.size_hint();
        // Include an input byte already read ahead.
        let lookahead = matches!(self.in_lookahead, Some(Some(_))) as usize;
        let in_lower = in_lower.saturating_add(lookahead);
        let in_upper = in_upper.and_then(|n| n.checked_add(lookahead));
        // After a maximum-length 0xFF block, no more output is needed if the input is empty.
        let rest = |n: usize, f: fn(usize) -> usize| {
            if self.last_run_0xff && n == 0 {
                0
            } else {
                f(n)
            }
        };
        let lower = held.saturating_add(rest(in_lower, encode_min_output_size));
        let upper = in_upper.and_then(|n| held.checked_add(rest(n, encode_max_output_size)));
        (lower, upper)
    }
}

/// Encode data into COBS/R encoded form, getting data from a `u8` iterator, and providing the output as an iterator.
///
/// The output data is COBS/R-encoded, containing no zero-bytes.
///
/// The caller must provide a `u8` iterator.
///
/// The return value is a `u8` iterator. This is suitable to [`Iterator::collect()`] into a byte
/// container.
///
///     let data = b"ABC\0ghij\0xyz".to_vec();
///     let data_cobs: Vec<u8> = cobs2::cobsr::encode_iter(data.into_iter()).collect();
///     assert_eq!(data_cobs, b"\x04ABC\x05ghijzxy");
///
pub fn encode_iter<I>(i: I) -> impl Iterator<Item = u8>
where
    I: Iterator<Item = u8>,
{
    EncodeIterator::<I>::new(i)
}

/// Encode data into COBS/R encoded form, getting data from a `&u8` iterator, and providing the output as an iterator.
///
/// The output data is COBS/R-encoded, containing no zero-bytes.
///
/// The caller must provide a `&u8` iterator.
///
/// The return value is a `u8` iterator. This is suitable to [`Iterator::collect()`] into a byte
/// container.
///
///     let data = b"ABC\0ghij\0xyz".to_vec();
///     let data_cobs: Vec<u8> = cobs2::cobsr::encode_ref_iter(data.iter()).collect();
///     assert_eq!(data_cobs, b"\x04ABC\x05ghijzxy");
///
pub fn encode_ref_iter<'a, I>(i: I) -> impl Iterator<Item = u8> + 'a
where
    I: Iterator<Item = &'a u8> + 'a,
{
    EncodeIterator::<_>::new(i.copied())
}

/// Decode COBS/R-encoded data, writing decoded data to the given [`CobsWrite`] sink.
///
/// Output is only ever appended to `out`, so any append-only sink can be used: a `&mut [u8]`
/// cursor, a `Vec<u8>`, or a user-defined container implementing [`CobsWrite`].
///
/// The following errors could be returned:
///
/// * [`Error::ZeroInEncodedData`]
/// * Any error returned by `out`. For a `&mut [u8]` sink, that is
///   [`Error::OutputBufferTooSmall`].
///
/// In the error case, `out` may hold partially decoded data.
///
/// Example:
///
///     let mut decode_buf = [0x55_u8; 1000];
///     let mut out: &mut [u8] = &mut decode_buf;
///     let data_cobs = b"\x04ABC\x05ghijzxy";
///     cobs2::cobsr::decode_to(&mut out, data_cobs).unwrap();
///     let unused_len = out.len();
///     let used_len = decode_buf.len() - unused_len;
///     assert_eq!(&decode_buf[..used_len], b"ABC\0ghij\0xyz");
///
///     # #[cfg(feature = "alloc")] {
///     let mut decode_vec = Vec::new();
///     cobs2::cobsr::decode_to(&mut decode_vec, data_cobs).unwrap();
///     assert_eq!(decode_vec, b"ABC\0ghij\0xyz");
///     # }
///
pub fn decode_to<W>(out: &mut W, mut in_buf: &[u8]) -> Result<()>
where
    W: CobsWrite + ?Sized,
{
    // Each COBS block is a code byte, followed by (code - 1) non-zero data bytes. A code byte of
    // less than 0xFF implies a zero after the block's data, except at the end of the data.
    while let Some((&code, rest)) = in_buf.split_first() {
        if code == 0 {
            return Err(Error::ZeroInEncodedData);
        }
        let run_len = code as usize - 1;
        if run_len > rest.len() {
            // COBS/R: a final length code that is greater than the remaining data is actually
            // the final data byte, moved to the length code's place.
            if rest.contains(&0) {
                return Err(Error::ZeroInEncodedData);
            }
            out.write_bytes(rest)?;
            return out.write_bytes(&[code]);
        }
        let run = &rest[..run_len];
        if run.contains(&0) {
            return Err(Error::ZeroInEncodedData);
        }
        out.write_bytes(run)?;
        in_buf = &rest[run_len..];
        if in_buf.is_empty() {
            // End of data. Exit, without outputting a trailing zero for the end of the data.
            break;
        }
        if code < 0xFF {
            out.write_bytes(&[0])?;
        }
    }
    Ok(())
}

/// Decode COBS/R-encoded data, writing decoded data to the given output buffer.
///
/// The caller must provide a reference to a suitably-sized output buffer.
/// [`decode_max_output_size()`] calculates the required output buffer size, for a given input
/// size.
///
/// The return value is a [`Result`] that in the [`Ok`] case is a slice of the decoded data in the
/// output buffer.
///
/// The following errors could be returned:
///
/// * [`Error::OutputBufferTooSmall`]
/// * [`Error::ZeroInEncodedData`]
///
/// See also [`decode_to()`], which can write to other types of output.
///
/// Example:
///
///     let mut decode_buf = [0x55_u8; 1000];
///     let data_cobs = b"\x04ABC\x05ghijzxy";
///     let decode_data = cobs2::cobsr::decode_array(&mut decode_buf, data_cobs);
///     assert_eq!(decode_data.unwrap(), b"ABC\0ghij\0xyz");
///
pub fn decode_array<'a>(out_buf: &'a mut [u8], in_buf: &[u8]) -> Result<&'a [u8]> {
    let out_len = out_buf.len();
    let mut out: &mut [u8] = &mut *out_buf;
    decode_to(&mut out, in_buf)?;
    let used_len = out_len - out.len();
    Ok(&out_buf[..used_len])
}

/// Decode COBS/R-encoded data, returning output as a vector of `u8`.
///
/// The return value is a [`Result`] that in the [`Ok`] case is a vector of `u8`.
///
/// The following errors could be returned:
///
/// * [`Error::ZeroInEncodedData`]
///
/// Example:
///
///     let data_cobs = b"\x04ABC\x05ghijzxy";
///     let decode_data = cobs2::cobsr::decode_vector(data_cobs);
///     assert_eq!(decode_data.unwrap(), b"ABC\0ghij\0xyz");
///
#[cfg(feature = "alloc")]
pub fn decode_vector(in_buf: &[u8]) -> Result<alloc::vec::Vec<u8>> {
    let mut out_vec = alloc::vec::Vec::<u8>::with_capacity(decode_max_output_size(in_buf.len()));
    decode_to(&mut out_vec, in_buf)?;
    Ok(out_vec)
}

struct DecodeIterator<I>
where
    I: Iterator<Item = u8>,
{
    in_iter: I,
    eof: bool,
    last_run: u8,
    count_run: u8,
}

impl<I> DecodeIterator<I>
where
    I: Iterator<Item = u8>,
{
    fn new(i: I) -> DecodeIterator<I> {
        return DecodeIterator {
            in_iter: i,
            eof: false,
            last_run: 0,
            count_run: 0,
        };
    }
}

impl<I> Iterator for DecodeIterator<I>
where
    I: Iterator<Item = u8>,
{
    type Item = u8;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if self.eof {
                self.eof = false;
                return None;
            }
            let in_iter_next = self.in_iter.next();
            let byte_val = in_iter_next.unwrap_or(0);
            if byte_val == 0 {
                // End of data. Reset the decoding state, so that if the input continues after
                // a zero delimiter, the next packet is decoded from a clean start.
                let last_run = self.last_run;
                let count_run = self.count_run;
                self.last_run = 0;
                self.count_run = 0;
                if count_run != 0 {
                    // COBS/R: the final length code is greater than the remaining data, so it
                    // is actually the final data byte. Output it, then end on the next call.
                    self.eof = true;
                    return Some(last_run);
                } else {
                    return None;
                }
            }
            if self.count_run == 0 {
                let last_run = self.last_run;
                self.last_run = byte_val;
                self.count_run = byte_val - 1;
                if last_run != 0 && last_run != 0xFF {
                    return Some(0);
                }
            } else {
                self.count_run -= 1;
                return Some(byte_val);
            }
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        if self.eof {
            // The next call returns None.
            return (0, Some(0));
        }
        // No lower bound can be given, because a zero in the input ends the output early.
        let (_, in_upper) = self.in_iter.size_hint();
        // Each input byte gives at most one output item, except that a packet's first length code
        // gives none. One more item can be output at the end of the input, for a block that is
        // in progress.
        let upper = in_upper.and_then(|n| {
            if self.last_run == 0 {
                Some(n)
            } else {
                n.checked_add(1)
            }
        });
        (0, upper)
    }
}

/// Decode COBS/R-encoded data, getting data from a `u8` iterator, and providing the output as an iterator.
///
/// The input data should be COBS/R-encoded, containing no zero-bytes.
///
/// The caller must provide a `u8` iterator.
///
/// The return value is a `u8` iterator. This is suitable to [`Iterator::collect()`] into a byte
/// container.
///
/// Unlike the other decode functions, no errors are returned by this function. Rather, decoding is
/// best-effort. In the event of any zero in the input, this will be regarded as end-of-data.
///
/// If the input continues after a zero, calling [`Iterator::next()`] again after the iterator has
/// returned [`None`] decodes the following data as a new packet. So a stream of zero-delimited
/// packets can be decoded one packet at a time, for example with [`Iterator::by_ref()`].
///
///     let data_cobs = b"\x04ABC\x05ghijzxy".to_vec();
///     let decode_data: Vec<u8> = cobs2::cobsr::decode_iter(data_cobs.into_iter()).collect();
///     assert_eq!(decode_data, b"ABC\0ghij\0xyz");
///
pub fn decode_iter<I>(i: I) -> impl Iterator<Item = u8>
where
    I: Iterator<Item = u8>,
{
    DecodeIterator::<I>::new(i)
}

/// Decode COBS/R-encoded data, getting data from a `&u8` iterator, and providing the output as an iterator.
///
/// The input data should be COBS/R-encoded, containing no zero-bytes.
///
/// The caller must provide a `&u8` iterator.
///
/// The return value is a `u8` iterator. This is suitable to [`Iterator::collect()`] into a byte
/// container.
///
/// Unlike the other decode functions, no errors are returned by this function. Rather, decoding is
/// best-effort. In the event of any zero in the input, this will be regarded as end-of-data.
///
/// If the input continues after a zero, calling [`Iterator::next()`] again after the iterator has
/// returned [`None`] decodes the following data as a new packet. So a stream of zero-delimited
/// packets can be decoded one packet at a time, for example with [`Iterator::by_ref()`].
///
///     let data_cobs = b"\x04ABC\x05ghijzxy".to_vec();
///     let decode_data: Vec<u8> = cobs2::cobsr::decode_ref_iter(data_cobs.iter()).collect();
///     assert_eq!(decode_data, b"ABC\0ghij\0xyz");
///
pub fn decode_ref_iter<'a, I>(i: I) -> impl Iterator<Item = u8> + 'a
where
    I: Iterator<Item = &'a u8> + 'a,
{
    DecodeIterator::<_>::new(i.copied())
}

struct DecodeResultIterator<I>
where
    I: Iterator<Item = u8>,
{
    in_iter: I,
    eof: bool,
    last_run: u8,
    count_run: u8,
}

impl<I> DecodeResultIterator<I>
where
    I: Iterator<Item = u8>,
{
    fn new(i: I) -> DecodeResultIterator<I> {
        return DecodeResultIterator {
            in_iter: i,
            eof: false,
            last_run: 0,
            count_run: 0,
        };
    }
}

impl<I> Iterator for DecodeResultIterator<I>
where
    I: Iterator<Item = u8>,
{
    type Item = Result<u8>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if self.eof {
                return None;
            }
            let in_iter_next = self.in_iter.next();
            if in_iter_next.is_none() {
                self.eof = true;
                if self.count_run != 0 {
                    return Some(Ok(self.last_run));
                } else {
                    return None;
                }
            }
            let byte_val = in_iter_next.unwrap();
            if byte_val == 0 {
                self.eof = true;
                return Some(Err(Error::ZeroInEncodedData));
            }
            if self.count_run == 0 {
                let last_run = self.last_run;
                self.last_run = byte_val;
                self.count_run = byte_val - 1;
                if last_run != 0 && last_run != 0xFF {
                    return Some(Ok(0));
                }
            } else {
                self.count_run -= 1;
                return Some(Ok(byte_val));
            }
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        if self.eof {
            // The next call returns None.
            return (0, Some(0));
        }
        // No lower bound can be given, because a zero in the input ends the output early.
        let (_, in_upper) = self.in_iter.size_hint();
        // Each input byte gives at most one output item, except that a packet's first length code
        // gives none. One more item can be output at the end of the input, for a block that is
        // in progress.
        let upper = in_upper.and_then(|n| {
            if self.last_run == 0 {
                Some(n)
            } else {
                n.checked_add(1)
            }
        });
        (0, upper)
    }
}

/// Decode COBS/R-encoded data, getting data from a `u8` iterator, and providing the output as an iterator.
///
/// The input data should be COBS/R-encoded, containing no zero-bytes.
///
/// The caller must provide a `u8` iterator.
///
/// The return value is a [`Result<u8>`] iterator. This is suitable to [`Iterator::collect()`] into a
/// byte container wrapped in [`Result`].
///
/// The following errors could be returned:
///
/// * [`Error::ZeroInEncodedData`]
///
/// Example:
///
///     let data_cobs = b"\x04ABC\x05ghijzxy".to_vec();
///     let decode_data: cobs2::Result<Vec<u8>> = cobs2::cobsr::decode_result_iter(data_cobs.into_iter()).collect();
///     assert_eq!(decode_data.unwrap(), b"ABC\0ghij\0xyz");
///
pub fn decode_result_iter<I>(i: I) -> impl Iterator<Item = Result<u8>>
where
    I: Iterator<Item = u8>,
{
    DecodeResultIterator::<I>::new(i)
}

/// Decode COBS/R-encoded data, getting data from a `&u8` iterator, and providing the output as an iterator.
///
/// The input data should be COBS/R-encoded, containing no zero-bytes.
///
/// The caller must provide a `&u8` iterator.
///
/// The return value is a [`Result<u8>`] iterator. This is suitable to [`Iterator::collect()`] into a
/// byte container wrapped in [`Result`].
///
/// The following errors could be returned:
///
/// * [`Error::ZeroInEncodedData`]
///
/// Example:
///
///     let data_cobs = b"\x04ABC\x05ghijzxy".to_vec();
///     let decode_data: cobs2::Result<Vec<u8>> = cobs2::cobsr::decode_result_ref_iter(data_cobs.iter()).collect();
///     assert_eq!(decode_data.unwrap(), b"ABC\0ghij\0xyz");
///
pub fn decode_result_ref_iter<'a, I>(i: I) -> impl Iterator<Item = Result<u8>> + 'a
where
    I: Iterator<Item = &'a u8> + 'a,
{
    DecodeResultIterator::<_>::new(i.copied())
}
