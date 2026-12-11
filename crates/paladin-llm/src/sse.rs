//! Line reassembly for streamed Server-Sent Events.
//!
//! A vendor's SSE body reaches an adapter as a sequence of network reads whose boundaries have
//! nothing to do with event boundaries: one read can end in the middle of a `data:` line, or in
//! the middle of a multi-byte character. Parsing each read on its own drops the event that
//! straddles the boundary, and the phase's terminal-frame guarantees (refusal, empty completion,
//! held stop reason, metadata) are decided at exactly one frame -- so losing that frame, or a
//! content frame before it, makes the guard report the wrong thing or nothing at all.
//!
//! [`SseLines`] holds the bytes of an incomplete line until its newline arrives and decodes only
//! whole lines, so a character split across two reads is decoded intact. Every streaming adapter
//! feeds it the raw bytes and loops over the complete lines it returns.
//!
//! The stream's end is a boundary too: [`SseLines::finish`] returns a final line that had no
//! trailing newline, which a transport that omits the last newline would otherwise lose.

/// The most bytes held for a single unterminated line. A vendor event is far smaller; the bound
/// only stops a peer that never sends a newline from growing the buffer without limit.
const MAX_PENDING_BYTES: usize = 4 * 1024 * 1024;

/// A line, complete or still unterminated, grew past the cap a [`SseLines`] was built with.
///
/// Carries the byte count seen when the cap was crossed: the whole line when it had already
/// ended, otherwise the bytes held so far (the line is at least that long).
///
/// Only the OpenAI Responses stream builds a checked reader, so a build without the `openai`
/// feature (a `deepseek`-only build, say) never constructs it; the lint is allowed there rather
/// than gating the type, so the tests below compile in every feature set (Phase 66 owner ruling
/// 2026-12-10, item 18).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(not(feature = "openai"), allow(dead_code))]
pub(crate) struct LineTooLong {
    /// How many bytes the offending line had when it was found to be over the cap.
    pub(crate) bytes: usize,
}

/// Reassembles complete text lines from arbitrarily split network reads.
///
/// [`SseLines::default`] keeps the original lenient behaviour: an unterminated line past
/// [`MAX_PENDING_BYTES`] is discarded with a warning. [`SseLines::with_max_line_bytes`] builds a
/// reader for a wire whose single line can carry a billed answer: it reports an over-long line
/// through [`SseLines::push_checked`] and never drops one.
#[derive(Debug, Default)]
pub(crate) struct SseLines {
    pending: Vec<u8>,
    /// The cap of a checked reader; `None` for the lenient default. Read only by
    /// [`SseLines::push_checked`], which only the `openai` feature calls.
    #[cfg_attr(not(feature = "openai"), allow(dead_code))]
    max_line_bytes: Option<usize>,
}

impl SseLines {
    /// A reader that errors, instead of discarding, on a line longer than `limit` bytes (its
    /// terminator not counted). Feed it through [`SseLines::push_checked`].
    #[cfg_attr(not(feature = "openai"), allow(dead_code))]
    pub(crate) fn with_max_line_bytes(limit: usize) -> Self {
        Self {
            pending: Vec::new(),
            max_line_bytes: Some(limit),
        }
    }

    /// Feed one network read; return every line it completed, without its line terminator.
    ///
    /// A trailing `\r` is stripped so `\r\n` framing reads the same as `\n`. Bytes after the last
    /// newline stay buffered for the next call.
    pub(crate) fn push(&mut self, bytes: &[u8]) -> Vec<String> {
        self.pending.extend_from_slice(bytes);
        let mut lines = Vec::new();
        while let Some(newline) = self.pending.iter().position(|byte| *byte == b'\n') {
            let line: Vec<u8> = self.pending.drain(..=newline).collect();
            lines.push(decode_line(&line));
        }
        if self.pending.len() > MAX_PENDING_BYTES {
            log::warn!(
                target: "paladin::sse",
                "discarding {} bytes of an unterminated stream line",
                self.pending.len()
            );
            self.pending.clear();
        }
        lines
    }

    /// [`SseLines::push`] for a reader built with [`SseLines::with_max_line_bytes`]: the same
    /// lines, plus a [`LineTooLong`] when a line (complete in this read, or still unterminated)
    /// is longer than the cap. Nothing is dropped silently.
    ///
    /// The complete lines read before an over-long line are always returned with the error, never
    /// dropped: one network read can hold a terminal event and then a line over the cap, and the
    /// terminal event settles the bill. The reader must not be fed again after an error.
    ///
    /// A reader built without a cap checks nothing here, exactly as [`SseLines::push`], and
    /// returns `None` for the error.
    #[cfg_attr(not(feature = "openai"), allow(dead_code))]
    pub(crate) fn push_checked(&mut self, bytes: &[u8]) -> (Vec<String>, Option<LineTooLong>) {
        let Some(limit) = self.max_line_bytes else {
            return (self.push(bytes), None);
        };
        self.pending.extend_from_slice(bytes);
        let mut lines = Vec::new();
        while let Some(newline) = self.pending.iter().position(|byte| *byte == b'\n') {
            if newline > limit {
                return (lines, Some(LineTooLong { bytes: newline }));
            }
            let line: Vec<u8> = self.pending.drain(..=newline).collect();
            lines.push(decode_line(&line));
        }
        if self.pending.len() > limit {
            let bytes = self.pending.len();
            return (lines, Some(LineTooLong { bytes }));
        }
        (lines, None)
    }

    /// The stream ended: return the held final line, if it had no trailing newline.
    pub(crate) fn finish(&mut self) -> Vec<String> {
        if self.pending.is_empty() {
            return Vec::new();
        }
        let line = std::mem::take(&mut self.pending);
        vec![decode_line(&line)]
    }
}

/// Decode one complete line, dropping its `\n` / `\r\n` terminator. Only a genuinely invalid
/// byte sequence is replaced; a character split across reads has been reassembled by now.
fn decode_line(raw: &[u8]) -> String {
    let text = String::from_utf8_lossy(raw);
    text.trim_end_matches(['\r', '\n']).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_split_across_reads_is_returned_once_complete() {
        let mut lines = SseLines::default();
        assert!(lines.push(b"data: {\"a\":").is_empty());
        assert_eq!(lines.push(b"1}\n\n"), vec!["data: {\"a\":1}", ""]);
    }

    #[test]
    fn several_lines_in_one_read_are_all_returned() {
        let mut lines = SseLines::default();
        assert_eq!(
            lines.push(b"data: one\r\ndata: two\n"),
            vec!["data: one", "data: two"]
        );
    }

    #[test]
    fn a_multibyte_character_split_across_reads_is_decoded_intact() {
        let bytes = "data: h\u{e9}llo\n".as_bytes();
        // Split inside the two-byte `e-acute`.
        let split = bytes.iter().position(|b| *b == 0xC3).unwrap_or(0) + 1;
        let mut lines = SseLines::default();
        assert!(lines.push(&bytes[..split]).is_empty());
        assert_eq!(lines.push(&bytes[split..]), vec!["data: h\u{e9}llo"]);
    }

    #[test]
    fn a_final_line_without_a_newline_is_returned_by_finish() {
        let mut lines = SseLines::default();
        assert!(lines.push(b"data: [DONE]").is_empty());
        assert_eq!(lines.finish(), vec!["data: [DONE]"]);
        assert!(lines.finish().is_empty());
    }

    #[test]
    fn an_unterminated_line_past_the_bound_is_discarded() {
        let mut lines = SseLines::default();
        let big = vec![b'x'; MAX_PENDING_BYTES + 1];
        assert!(lines.push(&big).is_empty());
        assert!(lines.finish().is_empty());
    }

    #[test]
    fn a_checked_reader_returns_the_same_lines_as_push_under_the_cap() {
        let mut lines = SseLines::with_max_line_bytes(64);
        assert_eq!(lines.push_checked(b"data: {\"a\":"), (vec![], None));
        assert_eq!(
            lines.push_checked(b"1}\r\n\n"),
            (vec!["data: {\"a\":1}".to_string(), String::new()], None)
        );
        assert_eq!(lines.push_checked(b"tail"), (vec![], None));
        assert_eq!(lines.finish(), vec!["tail"]);
    }

    #[test]
    fn a_complete_line_past_the_cap_is_an_error_not_a_drop() {
        let mut lines = SseLines::with_max_line_bytes(64);
        let mut read = vec![b'x'; 100];
        read.push(b'\n');
        assert_eq!(
            lines.push_checked(&read),
            (vec![], Some(LineTooLong { bytes: 100 }))
        );
    }

    #[test]
    fn an_unterminated_line_past_the_cap_is_an_error_not_a_drop() {
        let mut lines = SseLines::with_max_line_bytes(64);
        assert_eq!(lines.push_checked(&[b'x'; 64]), (vec![], None));
        assert_eq!(
            lines.push_checked(&[b'x'; 1]),
            (vec![], Some(LineTooLong { bytes: 65 }))
        );
    }

    #[test]
    fn a_line_of_exactly_the_cap_is_accepted() {
        let mut lines = SseLines::with_max_line_bytes(8);
        assert_eq!(
            lines.push_checked(b"12345678\n"),
            (vec!["12345678".to_string()], None)
        );
    }

    #[test]
    fn the_lines_read_before_an_over_long_line_come_back_with_the_error() {
        let mut lines = SseLines::with_max_line_bytes(16);
        let mut read = b"data: a\n".to_vec();
        read.extend_from_slice(&[b'x'; 40]);
        read.push(b'\n');
        assert_eq!(
            lines.push_checked(&read),
            (vec!["data: a".to_string()], Some(LineTooLong { bytes: 40 }))
        );
    }

    #[test]
    fn the_lines_before_an_unterminated_over_long_tail_come_back_with_the_error() {
        let mut lines = SseLines::with_max_line_bytes(16);
        let mut read = b"data: a\n".to_vec();
        read.extend_from_slice(&[b'x'; 17]);
        assert_eq!(
            lines.push_checked(&read),
            (vec!["data: a".to_string()], Some(LineTooLong { bytes: 17 }))
        );
    }
}
