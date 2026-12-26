/// Collects the `data` of server-sent events. Works on bytes so that a letter
/// split between two network chunks survives.
#[derive(Default)]
pub(crate) struct SseParser {
    buffer: Vec<u8>,
    data: Option<String>,
}

impl SseParser {
    pub(crate) fn push(&mut self, chunk: &[u8]) -> Vec<String> {
        self.buffer.extend_from_slice(chunk);
        let mut events = vec![];
        while let Some(end) = self.buffer.iter().position(|b| *b == b'\n') {
            let line: Vec<u8> = self.buffer.drain(..=end).collect();
            let line = String::from_utf8_lossy(&line);
            let line = line.trim_end_matches(['\r', '\n']);
            if line.is_empty() {
                events.extend(self.data.take());
            } else if let Some(value) = line.strip_prefix("data:") {
                let value = value.strip_prefix(' ').unwrap_or(value);
                match &mut self.data {
                    Some(data) => {
                        data.push('\n');
                        data.push_str(value);
                    }
                    None => self.data = Some(value.to_owned()),
                }
            }
        }
        events
    }
}

#[cfg(test)]
mod tests {
    use super::SseParser;

    #[test]
    fn splits_inside_turkish_letter() {
        let bytes = "data: {\"t\":\"ışık\"}\n\n".as_bytes();
        for cut in 0..=bytes.len() {
            let mut p = SseParser::default();
            let mut out = p.push(&bytes[..cut]);
            out.extend(p.push(&bytes[cut..]));
            assert_eq!(out, vec!["{\"t\":\"ışık\"}"], "cut at {cut}");
        }
    }

    #[test]
    fn handles_crlf_and_comments() {
        assert_eq!(SseParser::default().push(b": ping\r\ndata: a\r\n\r\n"), vec!["a"]);
    }

    #[test]
    fn partial_event_waits() {
        let mut p = SseParser::default();
        assert!(p.push(b"event: x\ndata: a\n").is_empty());
        assert_eq!(p.push(b"\ndata:b\n\n"), vec!["a", "b"]);
    }

    #[test]
    fn joins_multi_line_data() {
        assert_eq!(SseParser::default().push(b"data: a\ndata: b\n\n"), vec!["a\nb"]);
    }
}
