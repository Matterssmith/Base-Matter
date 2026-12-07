//! Matter ping presentation shared with the legacy provider's measured format.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

use crate::classic_template;
use std::time::Duration;

/// The official Matter-Bot Pong frame, with measured values only.
/// Socket is the local authenticated controller RTT, not WhatsApp network RTT.
pub fn matter_ping_message(socket: Duration, process: Duration) -> String {
    let socket_ms = socket.as_secs_f64() * 1000.0;
    let process_ms = process.as_secs_f64() * 1000.0;
    let total_ms = (socket + process).as_secs_f64() * 1000.0;
    classic_template::render(
        classic_template::layout("pong"),
        &[
            ("SOCKET", &format!("{socket_ms:.3}")),
            ("PROCESS", &format!("{process_ms:.3}")),
            ("TOTAL", &format!("{total_ms:.3}")),
        ],
    )
    .trim_end_matches('\n')
    .to_owned()
}

pub fn plain_ping_message(socket: Duration, process: Duration) -> String {
    format!(
        "Pong\nSocket: {:.3} ms\nProcess: {:.3} ms\nTotal: {:.3} ms",
        socket.as_secs_f64() * 1000.0,
        process.as_secs_f64() * 1000.0,
        (socket + process).as_secs_f64() * 1000.0,
    )
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PingMode {
    Quick,
    Total,
    General,
    Advanced,
    Detail,
}

/// Only exact, read-only Ping spellings are normalized before signing.
pub fn ping_request(text: &str) -> Option<PingMode> {
    let mut words = text.split_whitespace();
    let first = words.next()?;
    if first == "=/>all" {
        if words.next()? != "ping" {
            return None;
        }
    } else if !first.eq_ignore_ascii_case("=/>ping") {
        return None;
    }
    match (words.next(), words.next()) {
        (None, None) => Some(PingMode::General),
        (Some("quick"), None) => Some(PingMode::Quick),
        (Some("1"), None) => Some(PingMode::Total),
        (Some("2"), None) => Some(PingMode::General),
        (Some("3"), None) => Some(PingMode::Advanced),
        (Some("4" | "detail" | "detalle" | "detallado"), None) => Some(PingMode::Detail),
        _ => None,
    }
}

/// Explicit requests always override the socket default.
pub fn effective_ping_mode(text: &str, level: Option<u8>) -> Option<PingMode> {
    let mode = ping_request(text)?;
    let default_words = if text.split_whitespace().next() == Some("=/>all") {
        2
    } else {
        1
    };
    if text.split_whitespace().count() != default_words {
        return Some(mode);
    }
    Some(match level {
        Some(1) => PingMode::Total,
        Some(3) => PingMode::Advanced,
        Some(4) => PingMode::Detail,
        _ => PingMode::General,
    })
}

/// Monotonic measurements of the original response, not its later edit.
/// Anti is a subphase of process. The SDK return is not a server ACK.
pub struct PingTiming {
    pub socket: Duration,
    pub process: Duration,
    pub anti: Option<Duration>,
    pub prepare: Duration,
    pub send: Duration,
    pub total: Duration,
}

/// Continuous, monotone latency index; 10 normalized ms means 85%.
/// It is an operator-defined target, not an availability percentage.
fn ping_rating(duration: Duration, good_ms: f64) -> f64 {
    const POINTS: [(f64, f64); 8] = [
        (0.0, 100.0),
        (1.0, 98.0),
        (10.0, 85.0),
        (25.0, 70.0),
        (50.0, 55.0),
        (100.0, 40.0),
        (250.0, 20.0),
        (1000.0, 0.0),
    ];
    let ms = duration.as_secs_f64() * 1000.0 * (10.0 / good_ms);
    for pair in POINTS.windows(2) {
        let (left, high) = pair[0];
        let (right, low) = pair[1];
        if ms <= right {
            let score = high - (high - low) * (ms - left) / (right - left);
            return (score * 10.0).round() / 10.0;
        }
    }
    0.0
}

fn ping_symbol(score: f64) -> &'static str {
    if score >= 95.0 {
        "🟢"
    } else if score >= 80.0 {
        "🔵"
    } else if score >= 65.0 {
        "🟣"
    } else if score >= 50.0 {
        "🟡"
    } else if score >= 30.0 {
        "🟠"
    } else if score >= 10.0 {
        "🔴"
    } else {
        "⚫"
    }
}

fn rated_ping_ms(duration: Duration, good_ms: f64, plain: bool, width: usize) -> String {
    let score = ping_rating(duration, good_ms);
    let symbol = ping_symbol(score);
    if !plain {
        let latency =
            format!("{:>width$.3}", duration.as_secs_f64() * 1000.0).replace(' ', "\u{2007}");
        return format!("{latency}\u{202f}ms {symbol}{score:.1}%");
    }
    // Preserve the existing plain-style alignment.
    let latency = format!("{:>8.3}", duration.as_secs_f64() * 1000.0).replace(' ', " ");
    let percent = format!("{score:>5.1}").replace(' ', " ");
    format!("{latency} ms · {symbol} {percent}%")
}

impl PingTiming {
    pub fn report(&self, mode: PingMode, plain: bool) -> String {
        // Align ordinary millisecond values without widening every row for long delays.
        let width = format!("{:.3}", self.total.as_secs_f64() * 1000.0)
            .len()
            .clamp(5, 7);
        let total = rated_ping_ms(self.total, 10.0, plain, width);
        if mode == PingMode::Total {
            return if plain {
                format!("Pong\nTOTAL: {total}")
            } else {
                classic_template::render(
                    classic_template::layout("pong-total"),
                    &[("TOTAL", &total)],
                )
                .trim_end_matches('\n')
                .to_owned()
            };
        }
        let socket = rated_ping_ms(self.socket, 10.0, plain, width);
        let process = rated_ping_ms(self.process, 2.0, plain, width);
        let local = rated_ping_ms(self.socket + self.process, 10.0, plain, width);
        let anti = self
            .anti
            .map(|value| rated_ping_ms(value, 2.0, plain, width))
            .unwrap_or_else(|| "— · ⚪ N/A".to_owned());
        let prepare = rated_ping_ms(self.prepare, 0.5, plain, width);
        let send = rated_ping_ms(self.send, 10.0, plain, width);
        if plain {
            return match mode {
                PingMode::General => format!(
                    "Pong\nSocket IPC: {socket}\nProcess: {process}\nTotal local: {local}\nEnvío SDK: {send}\nTOTAL callback → SDK: {total}"
                ),
                PingMode::Advanced => format!(
                    "Pong\nSocket IPC: {socket}\nProcess: {process}\nAnti (incluido): {anti}\nTotal local: {local}\nPreparar Pong: {prepare}\nEnvío SDK: {send}\nTOTAL callback → SDK: {total}"
                ),
                _ => format!(
                    "Pong · detalle\nSocket IPC: {socket}\nProcess: {process}\nAnti (incluido): {anti}\nTotal local: {local}\nPreparar Pong: {prepare}\nEnvío SDK: {send}\nACK WA: no observado\nEdición excluida\nTOTAL callback → SDK: {total}"
                ),
            };
        }
        classic_template::render(
            classic_template::layout(match mode {
                PingMode::General => "pong-general",
                PingMode::Advanced => "pong-advanced",
                _ => "pong-detail",
            }),
            &[
                ("SOCKET", &socket),
                ("PROCESS", &process),
                ("ANTI", &anti),
                ("LOCAL", &local),
                ("PREPARE", &prepare),
                ("SEND", &send),
                ("TOTAL", &total),
            ],
        )
        .trim_end_matches('\n')
        .to_owned()
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn requested_level_overrides_vault_default() {
        assert_eq!(effective_ping_mode("=/>ping", None), Some(PingMode::General));
        assert_eq!(effective_ping_mode("=/>ping", Some(4)), Some(PingMode::Detail));
        assert_eq!(effective_ping_mode("=/>ping 1", Some(4)), Some(PingMode::Total));
        assert_eq!(effective_ping_mode("=/>ping 2", Some(1)), Some(PingMode::General));
        assert_eq!(effective_ping_mode("=/>ping 3", None), Some(PingMode::Advanced));
        assert!(ping_request("=/>ping 5").is_none());
        assert!(ping_request("=/>ping 2 extra").is_none());
        assert_eq!(effective_ping_mode("=/>all ping", Some(4)), Some(PingMode::Detail));
        assert_eq!(effective_ping_mode("=/>all ping 2", Some(4)), Some(PingMode::General));
        assert!(ping_request("=/>all ping 2 extra").is_none());
        assert!(ping_request("=/>all menus").is_none());
        assert!(ping_request("=/>all restart").is_none());
    }

    #[test]
    fn detail_never_claims_network_ack_or_unmeasured_anti() {
        let timing = PingTiming {
            socket: Duration::from_millis(3),
            process: Duration::from_millis(2),
            anti: None,
            prepare: Duration::from_millis(1),
            send: Duration::from_millis(4),
            total: Duration::from_millis(10),
        };
        let report = timing.report(PingMode::Detail, true);
        assert!(report.contains("ACK WA: no observado"));
        assert!(report.contains("N/A"));
        assert!(report.contains("10.000"));
        assert!(!timing.report(PingMode::Total, false).contains("Process"));
    }
}
