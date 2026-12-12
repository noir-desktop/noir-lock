use crate::auth_controller::AuthState;

pub const WRONG_PASSWORD: &str = "Wrong password. Try again.";
pub const COULD_NOT_VERIFY: &str = "Could not verify the password.";

#[derive(Debug, PartialEq, Eq)]
pub struct FieldView {
    pub enabled: bool,
    pub message: Option<&'static str>,
    pub error: bool,
}

pub fn view_for(state: AuthState) -> FieldView {
    let message = match state {
        AuthState::Denied => Some(WRONG_PASSWORD),
        AuthState::Failed => Some(COULD_NOT_VERIFY),
        _ => None,
    };
    FieldView {
        enabled: !matches!(state, AuthState::Verifying | AuthState::Approved),
        message,
        error: message.is_some(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_view_is_enabled_without_message() {
        let view = view_for(AuthState::Idle);
        assert!(view.enabled);
        assert_eq!(view.message, None);
        assert!(!view.error);
    }

    #[test]
    fn verifying_view_is_disabled() {
        assert!(!view_for(AuthState::Verifying).enabled);
    }

    #[test]
    fn denied_view_has_message_text() {
        let view = view_for(AuthState::Denied);
        assert_eq!(view.message, Some(WRONG_PASSWORD));
        assert!(view.error && view.enabled);
    }

    #[test]
    fn failed_view_has_the_second_message() {
        assert_eq!(view_for(AuthState::Failed).message, Some(COULD_NOT_VERIFY));
    }
}
