use std::time::Duration;

/// Deterministic exponential backoff policy that preserves attempt counts
/// across failed reconnect attempts until `mark_connected()` is called.
#[derive(Debug, Clone)]
pub struct ReconnectPolicy {
    pub max_attempts: u32,
    pub base_delay_ms: u64,
    pub max_delay_ms: u64,
    attempt: u32,
}

impl ReconnectPolicy {
    pub fn new(max_attempts: u32, base_delay_ms: u64, max_delay_ms: u64) -> Self {
        Self {
            max_attempts,
            base_delay_ms: base_delay_ms.max(100),
            max_delay_ms: max_delay_ms.max(base_delay_ms.max(100)),
            attempt: 0,
        }
    }

    pub fn default_stream_policy() -> Self {
        Self::new(8, 1_000, 30_000)
    }

    pub fn current_attempt(&self) -> u32 {
        self.attempt
    }

    pub fn mark_connected(&mut self) {
        self.attempt = 0;
    }

    pub fn reset(&mut self) {
        self.attempt = 0;
    }

    /// Advances attempt counter and returns next backoff duration, or `None`
    /// if `max_attempts` has been exhausted.
    pub fn next_delay(&mut self, jitter_factor: f64) -> Option<Duration> {
        if self.attempt >= self.max_attempts {
            return None;
        }
        let exp = 2u64.saturating_pow(self.attempt.min(16));
        let raw = self.base_delay_ms.saturating_mul(exp).min(self.max_delay_ms);
        let clamped_jitter = jitter_factor.clamp(0.0, 0.25);
        let jittered = ((raw as f64) * (1.0 + clamped_jitter)).round() as u64;
        self.attempt += 1;
        Some(Duration::from_millis(jittered.min(self.max_delay_ms)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backoff_respects_max_attempts_until_marked_connected() {
        let mut policy = ReconnectPolicy::new(3, 1_000, 5_000);
        assert_eq!(policy.next_delay(0.0), Some(Duration::from_millis(1_000)));
        assert_eq!(policy.next_delay(0.0), Some(Duration::from_millis(2_000)));
        assert_eq!(policy.next_delay(0.0), Some(Duration::from_millis(4_000)));
        assert_eq!(policy.next_delay(0.0), None);
        assert_eq!(policy.current_attempt(), 3);

        policy.mark_connected();
        assert_eq!(policy.current_attempt(), 0);
        assert_eq!(policy.next_delay(0.0), Some(Duration::from_millis(1_000)));
    }
}
