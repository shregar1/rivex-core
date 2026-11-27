//! Server-Sent Events (SSE) formatter.

use crate::abstraction::UtilityTrait;

/// SSE event formatter.
pub struct SSEEvent;

impl SSEEvent {
    /// Format a single SSE event from its components. The result
    /// is a complete event block (terminated with a blank line).
    pub fn format(
        data: &str,
        event: Option<&str>,
        id: Option<&str>,
        retry: Option<u32>,
    ) -> String {
        let mut lines = Vec::new();
        if let Some(id) = id {
            let sanitized = id.replace(['\n', '\r', '\0'], "");
            lines.push(format!("id: {sanitized}"));
        }
        if let Some(event) = event {
            let sanitized = event.replace(['\n', '\r', '\0'], "");
            lines.push(format!("event: {sanitized}"));
        }
        if let Some(retry) = retry {
            lines.push(format!("retry: {retry}"));
        }
        for line in data.split('\n') {
            lines.push(format!("data: {line}"));
        }
        lines.push(String::new());
        lines.push(String::new());
        lines.join("\n")
    }
}

impl UtilityTrait for SSEEvent {
    fn utility_kind(&self) -> &'static str {
        "sse_event"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn simple() {
        assert_eq!(SSEEvent::format("hello", None, None, None), "data: hello\n\n");
    }
    #[test]
    fn full() {
        let e = SSEEvent::format("payload", Some("msg"), Some("42"), Some(3000));
        assert!(e.contains("id: 42\n"));
        assert!(e.contains("event: msg\n"));
        assert!(e.contains("retry: 3000\n"));
        assert!(e.contains("data: payload\n"));
    }
    #[test]
    fn multiline_data() {
        let e = SSEEvent::format("line1\nline2", None, None, None);
        assert!(e.contains("data: line1\n"));
        assert!(e.contains("data: line2\n"));
    }
    #[test]
    fn utility_kind() {
        assert_eq!(SSEEvent.utility_kind(), "sse_event");
    }
}
