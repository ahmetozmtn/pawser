//! Commands return stable state identifiers. The caller selects the language.
use dbus::{Message, blocking::Connection};
use std::time::Duration;

pub const NAME: &str = "org.pawser.Daemon";
pub const INTERFACE: &str = "org.pawser.Control";
pub const PATH: &str = "/Pawser";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Command {
    Status,
    Pause,
    Resume,
    Quit,
}

impl Command {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "status" => Some(Self::Status),
            "pause" => Some(Self::Pause),
            "resume" => Some(Self::Resume),
            "quit" => Some(Self::Quit),
            _ => None,
        }
    }

    pub fn send(self) -> Result<&'static str, &'static str> {
        let member = match self {
            Self::Status => "Status",
            Self::Pause => "Pause",
            Self::Resume => "Resume",
            Self::Quit => "Quit",
        };
        let bus = Connection::new_session().map_err(|_| "control-error")?;
        let proxy = bus.with_proxy(NAME, PATH, Duration::from_secs(6));
        let (state,): (String,) = proxy
            .method_call(INTERFACE, member, ())
            .map_err(|e| match e.name() {
                Some(
                    "org.freedesktop.DBus.Error.ServiceUnknown"
                    | "org.freedesktop.DBus.Error.NameHasNoOwner",
                ) => "control-offline",
                _ => "control-error",
            })?;
        match state.as_str() {
            "running" => Ok("control-running"),
            "waiting" => Ok("control-waiting"),
            "locked" => Ok("control-locked"),
            "paused" => Ok("status-paused"),
            "locked-paused" => Ok("control-locked-paused"),
            "quitting" => Ok("control-quitting"),
            _ => Err("control-error"),
        }
    }

    pub fn from_call(msg: &Message) -> Option<Self> {
        if msg.path().as_deref() != Some(PATH) || msg.interface().as_deref() != Some(INTERFACE) {
            return None;
        }
        match msg.member().as_deref()? {
            "Status" => Some(Self::Status),
            "Pause" => Some(Self::Pause),
            "Resume" => Some(Self::Resume),
            "Quit" => Some(Self::Quit),
            _ => None,
        }
    }
}

#[derive(Default)]
pub struct Lifecycle {
    pub locked: bool,
    pub paused: bool,
}

impl Lifecycle {
    pub fn tracking(&self) -> bool {
        !self.locked && !self.paused
    }

    pub fn status(&self, ready: bool) -> &'static str {
        match (self.locked, self.paused) {
            (true, true) => "locked-paused",
            (true, false) => "locked",
            (false, true) => "paused",
            (false, false) if ready => "running",
            _ => "waiting",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unlock_keeps_user_pause_and_resume_never_unlocks() {
        let mut state = Lifecycle::default();
        assert_eq!(state.status(false), "waiting");
        state.paused = true;
        state.locked = true;
        assert_eq!(state.status(true), "locked-paused");
        state.locked = false;
        assert!(!state.tracking());
        assert_eq!(state.status(false), "paused");
        state.locked = true;
        state.paused = false;
        assert!(!state.tracking());
        assert_eq!(state.status(true), "locked");
        state.locked = false;
        assert!(state.tracking());
        assert_eq!(state.status(true), "running");
    }

    #[test]
    fn only_explicit_control_methods_on_the_control_interface_are_commands() {
        for (interface, method, expected) in [
            (INTERFACE, "Pause", Some(Command::Pause)),
            ("org.pawser.Input", "Pause", None),
            (INTERFACE, "Position", None),
            (INTERFACE, "Unknown", None),
        ] {
            let msg = Message::new_method_call(NAME, PATH, interface, method).unwrap();
            assert_eq!(Command::from_call(&msg), expected);
        }
    }
}
