# Session lock spike

The spike is complete. The Noir Desktop workspace records the decision and
compositor results in ADR 0001, Session lock library. The project uses
`gtk4-session-lock` with `ext-session-lock-v1` on Niri and Umbriel.

The current binary requires PAM to unlock the session. See
[the manual PAM test](pam-manual-test.md) for setup and recovery.
