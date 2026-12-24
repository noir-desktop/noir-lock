# Recovery

If the lock screen stays up with no password field, switch to a TTY with `Ctrl+Alt+F3`, log in and kill the locker:

```bash
pkill -x noir-lock
```

The compositor keeps the session locked (that is the `ext-session-lock-v1` contract). A new `noir-lock` instance recovers the session, so run it again from your graphical session and unlock with your password. If that fails, restart the compositor from the TTY.
