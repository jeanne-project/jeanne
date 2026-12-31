use futures_util::{Stream, StreamExt};
use std::collections::VecDeque;
use std::pin::Pin;

const UTF8_BOM: [u8; 3] = [0xEF, 0xBB, 0xBF];

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SseEvent {
    pub(crate) data: String,
}

/// Parseur SSE (Server-Sent Events) minimaliste et sans panic, tolérant au BOM UTF-8
/// en début de flux (y compris découpé entre plusieurs fragments réseau).
pub(crate) struct SseStream<S> {
    inner: Pin<Box<S>>,
    raw_buf: Vec<u8>,
    data_lines: Vec<String>,
    pending_events: VecDeque<String>,
    strip_bom_pending: bool,
    eof: bool,
}

impl<S> SseStream<S> {
    pub(crate) fn new(stream: S) -> Self {
        Self {
            inner: Box::pin(stream),
            raw_buf: Vec::new(),
            data_lines: Vec::new(),
            pending_events: VecDeque::new(),
            strip_bom_pending: true,
            eof: false,
        }
    }

    fn maybe_strip_bom(&mut self, force: bool) {
        if !self.strip_bom_pending {
            return;
        }
        if self.raw_buf.len() >= UTF8_BOM.len() {
            if self.raw_buf.starts_with(&UTF8_BOM) {
                self.raw_buf.drain(..UTF8_BOM.len());
            }
            self.strip_bom_pending = false;
        } else if force {
            self.strip_bom_pending = false;
        }
    }

    fn process_line(&mut self, line_bytes: &[u8]) {
        let line_bytes = line_bytes.strip_suffix(b"\r").unwrap_or(line_bytes);
        let line = String::from_utf8_lossy(line_bytes);

        if line.is_empty() {
            if !self.data_lines.is_empty() {
                self.pending_events.push_back(self.data_lines.join("\n"));
                self.data_lines.clear();
            }
            return;
        }

        if line.starts_with(':') {
            return;
        }

        if let Some(rest) = line.strip_prefix("data:") {
            let value = rest.strip_prefix(' ').unwrap_or(rest);
            self.data_lines.push(value.to_string());
        } else if line == "data" {
            self.data_lines.push(String::new());
        }
    }

    fn drain_complete_lines(&mut self) {
        while let Some(pos) = self.raw_buf.iter().position(|&b| b == b'\n') {
            let line_bytes: Vec<u8> = self.raw_buf.drain(..=pos).collect();
            let without_lf = &line_bytes[..line_bytes.len() - 1];
            self.process_line(without_lf);
        }
    }

    fn finalize_eof(&mut self) {
        self.eof = true;
        self.maybe_strip_bom(true);
        if !self.raw_buf.is_empty() {
            let trailing = std::mem::take(&mut self.raw_buf);
            self.process_line(&trailing);
        }
        if !self.data_lines.is_empty() {
            self.pending_events.push_back(self.data_lines.join("\n"));
            self.data_lines.clear();
        }
    }
}

impl<S, B, E> SseStream<S>
where
    S: Stream<Item = std::result::Result<B, E>>,
    B: AsRef<[u8]>,
{
    pub(crate) async fn next_event(&mut self) -> Option<std::result::Result<SseEvent, E>> {
        loop {
            if let Some(data) = self.pending_events.pop_front() {
                return Some(Ok(SseEvent { data }));
            }

            if self.eof {
                return None;
            }

            match self.inner.next().await {
                Some(Ok(chunk)) => {
                    self.raw_buf.extend_from_slice(chunk.as_ref());
                    self.maybe_strip_bom(false);
                    if !self.strip_bom_pending {
                        self.drain_complete_lines();
                    }
                }
                Some(Err(err)) => {
                    self.eof = true;
                    return Some(Err(err));
                }
                None => {
                    self.finalize_eof();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use futures_util::stream;

    async fn collect_events(chunks: Vec<Vec<u8>>) -> Vec<String> {
        let s = stream::iter(
            chunks
                .into_iter()
                .map(Ok::<Vec<u8>, std::convert::Infallible>),
        );
        let mut sse = SseStream::new(s);
        let mut out = Vec::new();
        while let Some(res) = sse.next_event().await {
            let Ok(ev) = res;
            out.push(ev.data);
        }
        out
    }

    #[tokio::test]
    async fn test_standard_lf_and_crlf_events_and_done() {
        let events = collect_events(vec![
            b"data: hello\n\ndata: world\r\n\r\ndata: [DONE]\n\n".to_vec(),
        ])
        .await;
        assert_eq!(events, vec!["hello", "world", "[DONE]"]);
    }

    #[tokio::test]
    async fn test_utf8_bom_single_chunk_and_split_chunks() {
        let single = collect_events(vec![b"\xEF\xBB\xBFdata: ok\n\n".to_vec()]).await;
        assert_eq!(single, vec!["ok"]);

        let split =
            collect_events(vec![vec![0xEF], vec![0xBB, 0xBF], b"data: ok\n\n".to_vec()]).await;
        assert_eq!(split, vec!["ok"]);

        // Single-byte non-BOM payload must not be dropped at EOF
        let short = collect_events(vec![vec![0xEF]]).await;
        assert!(short.is_empty());
    }

    #[tokio::test]
    async fn test_chunk_split_mid_line_and_multibyte_utf8() {
        let events = collect_events(vec![
            b"data: caf\xC3".to_vec(),
            b"\xA9 ".to_vec(),
            b"au lait\n\n".to_vec(),
        ])
        .await;
        assert_eq!(events, vec!["café au lait"]);
    }

    #[tokio::test]
    async fn test_multiline_data_comments_and_other_fields() {
        let payload =
            b": keep-alive\nevent: message\nid: 42\nretry: 1000\ndata: line1\ndata:line2\ndata\n\n";
        let events = collect_events(vec![payload.to_vec()]).await;
        assert_eq!(events, vec!["line1\nline2\n"]);
    }
}
