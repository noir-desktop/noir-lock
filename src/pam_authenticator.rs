use crate::auth::{AuthOutcome, Authenticator, Password};
use nix::unistd::{Uid, User};
use pam_client::{Context, ConversationHandler, ErrorCode, Flag};
use std::ffi::{CStr, CString};
use std::path::Path;

const SERVICE: &str = "noir-lock";
const SERVICE_FILE: &str = "/etc/pam.d/noir-lock";

pub struct PamAuthenticator;

impl Authenticator for PamAuthenticator {
    fn authenticate(&mut self, password: Password) -> AuthOutcome {
        authenticate_with_service(Path::new(SERVICE_FILE), password)
    }
}

fn authenticate_with_service(service_file: &Path, password: Password) -> AuthOutcome {
    // Without this check Linux-PAM may select the policy for "other".
    match service_file.metadata() {
        Ok(metadata) if metadata.is_file() => {}
        Ok(_) => return AuthOutcome::Failed("PAM service is not a regular file".into()),
        Err(error) => return AuthOutcome::Failed(format!("PAM service {SERVICE}: {error}")),
    }
    let owner = match User::from_uid(Uid::current()) {
        Ok(Some(owner)) => owner,
        Ok(None) => return AuthOutcome::Failed("process owner is not in the user database".into()),
        Err(error) => {
            return AuthOutcome::Failed(format!("could not resolve process owner: {error}"));
        }
    };
    let mut context = match Context::new(
        SERVICE,
        Some(&owner.name),
        PasswordConversation::new(password),
    ) {
        Ok(context) => context,
        Err(error) => {
            return AuthOutcome::Failed(format!("could not start PAM: {:?}", error.code()));
        }
    };
    if let Err(error) = context.authenticate(Flag::DISALLOW_NULL_AUTHTOK) {
        return classify(error.code());
    }
    if !context.conversation().sent {
        return AuthOutcome::Failed("PAM did not request the password".into());
    }
    if let Err(error) = context.acct_mgmt(Flag::NONE) {
        return AuthOutcome::Failed(format!("PAM account check: {:?}", error.code()));
    }
    AuthOutcome::Approved
}

fn classify(code: ErrorCode) -> AuthOutcome {
    match code {
        ErrorCode::AUTH_ERR | ErrorCode::USER_UNKNOWN | ErrorCode::MAXTRIES => AuthOutcome::Denied,
        _ => AuthOutcome::Failed(format!("PAM authentication: {code:?}")),
    }
}

struct PasswordConversation {
    password: Password,
    sent: bool,
}

impl PasswordConversation {
    fn new(password: Password) -> Self {
        Self {
            password,
            sent: false,
        }
    }
}

impl ConversationHandler for PasswordConversation {
    fn prompt_echo_off(&mut self, _: &CStr) -> Result<CString, ErrorCode> {
        let bytes = self.password.as_bytes();
        let reply = if bytes.is_empty() || bytes.contains(&0) {
            Err(ErrorCode::CONV_ERR)
        } else {
            CString::new(bytes).map_err(|_| ErrorCode::CONV_ERR)
        };
        self.password.wipe();
        self.sent |= reply.is_ok();
        reply
    }

    fn prompt_echo_on(&mut self, _: &CStr) -> Result<CString, ErrorCode> {
        self.password.wipe();
        Err(ErrorCode::CONV_ERR)
    }

    fn binary_prompt(&mut self, _: u8, _: &[u8]) -> Result<(u8, Vec<u8>), ErrorCode> {
        self.password.wipe();
        Err(ErrorCode::CONV_ERR)
    }

    fn text_info(&mut self, _: &CStr) {}

    fn error_msg(&mut self, _: &CStr) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn service_name_is_noir_lock() {
        assert_eq!(SERVICE, "noir-lock");
    }

    #[test]
    fn auth_error_is_denied() {
        assert_eq!(classify(ErrorCode::AUTH_ERR), AuthOutcome::Denied);
    }

    #[test]
    fn service_error_is_failed() {
        assert!(matches!(
            classify(ErrorCode::SERVICE_ERR),
            AuthOutcome::Failed(_)
        ));
    }

    #[test]
    fn conversation_answers_the_password_once() {
        let mut conversation = PasswordConversation::new(Password::new("unit-test-fixture"));
        let prompt = CString::new("Password: ").unwrap();
        let first = conversation.prompt_echo_off(&prompt).unwrap();
        assert_eq!(first.as_bytes(), b"unit-test-fixture");
        assert!(conversation.prompt_echo_off(&prompt).is_err());
    }

    #[test]
    fn conversation_refuses_visible_prompts() {
        let mut conversation = PasswordConversation::new(Password::new("unit-test-fixture"));
        let prompt = CString::new("Login: ").unwrap();
        assert!(conversation.prompt_echo_on(&prompt).is_err());
    }

    #[test]
    fn absent_service_fails_before_pam_fallback() {
        let dir = std::env::temp_dir().join(format!("noir-lock-absent-{:?}", std::process::id()));
        let outcome =
            authenticate_with_service(&dir.join(SERVICE), Password::new("unit-test-fixture"));
        assert!(matches!(outcome, AuthOutcome::Failed(reason) if reason.contains("PAM service")));
    }

    #[test]
    fn conversation_rejects_nul_and_wipes_the_password() {
        let mut conversation = PasswordConversation::new(Password::new("unit\0test"));
        assert_eq!(
            conversation.prompt_echo_off(c"Password: "),
            Err(ErrorCode::CONV_ERR)
        );
        assert!(conversation.password.is_empty());
    }
}
