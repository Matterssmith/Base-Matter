//! Offline admission state for explicit code-only enrollment.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    AwaitingCode,
    AwaitingRegistration,
    AwaitingAuthenticatedOpen,
    Verified,
    Rejected,
}

/// Does not create a socket, save credentials or retain the pairing code.
/// A caller must authenticate the local operator and supply identity checks
/// from verified SDK credentials, never from a typed phone or message.
pub struct CodeEnrollment {
    stage: Stage,
    deadline: Instant,
}

impl CodeEnrollment {
    pub fn new(now: Instant, explicit_local_opt_in: bool) -> Option<Self> {
        explicit_local_opt_in.then(|| Self {
            stage: Stage::AwaitingCode,
            deadline: now + Duration::from_secs(120),
        })
    }

    pub fn stage(&self) -> Stage {
        self.stage
    }

    fn transition(&mut self, now: Instant, required: Stage, next: Stage, valid: bool) -> bool {
        if now >= self.deadline || self.stage != required || !valid {
            self.stage = Stage::Rejected;
            return false;
        }
        self.stage = next;
        true
    }

    pub fn code_acknowledged(&mut self, now: Instant, code: &str) -> bool {
        self.transition(
            now,
            Stage::AwaitingCode,
            Stage::AwaitingRegistration,
            code.len() == 8
                && code
                    .bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit()),
        )
    }

    pub fn registered(&mut self, now: Instant, identity_verified: bool) -> bool {
        self.transition(
            now,
            Stage::AwaitingRegistration,
            Stage::AwaitingAuthenticatedOpen,
            identity_verified,
        )
    }

    /// Require a fresh authenticated Open after registration, including the
    /// expected account identity. A request ACK is never a successful login.
    pub fn authenticated_open(&mut self, now: Instant, identity_verified: bool) -> bool {
        self.transition(
            now,
            Stage::AwaitingAuthenticatedOpen,
            Stage::Verified,
            identity_verified,
        )
    }

    /// The caller must close the transport and discard staged auth on any QR
    /// event, unexpected pairing method, timeout, or transport error.
    pub fn reject(&mut self) {
        self.stage = Stage::Rejected;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_explicit_code_then_verified_registration_and_open() {
        let now = Instant::now();
        assert!(CodeEnrollment::new(now, false).is_none());
        let mut attempt = CodeEnrollment::new(now, true).unwrap();
        assert!(attempt.code_acknowledged(now, "A1B2C3D4"));
        assert_eq!(attempt.stage(), Stage::AwaitingRegistration);
        assert!(attempt.registered(now, true));
        assert_eq!(attempt.stage(), Stage::AwaitingAuthenticatedOpen);
        assert!(attempt.authenticated_open(now, true));
        assert_eq!(attempt.stage(), Stage::Verified);
    }

    #[test]
    fn malformed_repeated_out_of_order_and_expired_attempts_fail_closed() {
        let now = Instant::now();
        for code in ["", "1234567", "123456789", "abc12345", "1234-567"] {
            let mut attempt = CodeEnrollment::new(now, true).unwrap();
            assert!(!attempt.code_acknowledged(now, code));
            assert_eq!(attempt.stage(), Stage::Rejected);
        }
        let mut attempt = CodeEnrollment::new(now, true).unwrap();
        assert!(!attempt.registered(now, true));
        assert!(!attempt.code_acknowledged(now, "A1B2C3D4"));
        let mut attempt = CodeEnrollment::new(now, true).unwrap();
        assert!(attempt.code_acknowledged(now, "A1B2C3D4"));
        assert!(!attempt.code_acknowledged(now, "A1B2C3D4"));
        let mut attempt = CodeEnrollment::new(now, true).unwrap();
        assert!(!attempt.code_acknowledged(now + Duration::from_secs(120), "A1B2C3D4"));
    }

    #[test]
    fn qr_or_identity_mismatch_cannot_be_recovered_in_same_attempt() {
        let now = Instant::now();
        let mut attempt = CodeEnrollment::new(now, true).unwrap();
        assert!(attempt.code_acknowledged(now, "A1B2C3D4"));
        attempt.reject();
        assert!(!attempt.registered(now, true));
        assert!(!attempt.authenticated_open(now, true));
        let mut attempt = CodeEnrollment::new(now, true).unwrap();
        assert!(attempt.code_acknowledged(now, "A1B2C3D4"));
        assert!(!attempt.registered(now, false));
        let mut attempt = CodeEnrollment::new(now, true).unwrap();
        assert!(attempt.code_acknowledged(now, "A1B2C3D4"));
        assert!(attempt.registered(now, true));
        assert!(!attempt.authenticated_open(now, false));
    }
}
