use crate::auth::{AuthOutcome, Password};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AuthState {
    #[default]
    Idle,
    Verifying,
    Approved,
    Denied,
    Failed,
}

pub enum Submit {
    Start(Password),
    Ignored,
    Rejected,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    Unlock,
    ShowDenied,
    ShowFailed(String),
}

#[derive(Default)]
pub struct AuthController {
    state: AuthState,
}

impl AuthController {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn state(&self) -> AuthState {
        self.state
    }

    pub fn submit(&mut self, text: &str) -> Submit {
        self.submit_password(Password::new(text))
    }

    pub fn submit_password(&mut self, password: Password) -> Submit {
        if matches!(self.state, AuthState::Verifying | AuthState::Approved) {
            return Submit::Ignored;
        }
        if password.is_empty() {
            self.state = AuthState::Denied;
            return Submit::Rejected;
        }
        self.state = AuthState::Verifying;
        Submit::Start(password)
    }

    pub fn finish(&mut self, outcome: AuthOutcome) -> Option<Action> {
        if self.state != AuthState::Verifying {
            return None;
        }

        let (state, action) = match outcome {
            AuthOutcome::Approved => (AuthState::Approved, Action::Unlock),
            AuthOutcome::Denied => (AuthState::Denied, Action::ShowDenied),
            AuthOutcome::Failed(reason) => (AuthState::Failed, Action::ShowFailed(reason)),
        };
        self.state = state;
        Some(action)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn verifying() -> AuthController {
        let mut controller = AuthController::new();
        assert!(matches!(controller.submit("x"), Submit::Start(_)));
        controller
    }

    #[test]
    fn denied_shows_wrong_password() {
        let mut controller = verifying();
        assert_eq!(
            controller.finish(AuthOutcome::Denied),
            Some(Action::ShowDenied)
        );
        assert_eq!(controller.state(), AuthState::Denied);
    }

    #[test]
    fn failed_keeps_the_session_locked() {
        let mut controller = verifying();
        let action = controller.finish(AuthOutcome::Failed("service missing".into()));
        assert_eq!(action, Some(Action::ShowFailed("service missing".into())));
        assert_eq!(controller.state(), AuthState::Failed);
    }

    #[test]
    fn approved_is_the_only_unlock() {
        let mut controller = verifying();
        assert_eq!(
            controller.finish(AuthOutcome::Approved),
            Some(Action::Unlock)
        );
    }

    #[test]
    fn second_submit_is_ignored_while_verifying() {
        let mut controller = verifying();
        assert!(matches!(controller.submit("y"), Submit::Ignored));
    }

    #[test]
    fn late_result_is_discarded() {
        let mut controller = AuthController::new();
        assert_eq!(controller.finish(AuthOutcome::Approved), None);
    }

    #[test]
    fn empty_password_counts_as_denied_without_pam() {
        let mut controller = AuthController::new();
        assert!(matches!(controller.submit(""), Submit::Rejected));
        assert_eq!(controller.state(), AuthState::Denied);
    }
}
