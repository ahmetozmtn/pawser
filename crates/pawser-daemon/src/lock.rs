//! Subscribe before querying the initial state. Losing the verified service
//! terminates tracking rather than treating an unknown state as unlocked.
use dbus::{Message, MessageType, blocking::Connection};
use std::time::Duration;

const SERVICE: &str = "org.freedesktop.ScreenSaver";
const PATH: &str = "/ScreenSaver";
const DBUS: &str = "org.freedesktop.DBus";
const TIMEOUT: Duration = Duration::from_secs(2);

pub struct ScreenLock(String);

impl ScreenLock {
    pub fn watch(bus: &Connection) -> dbus::Result<Self> {
        bus.add_match_no_cb(&format!("type='signal',sender='{DBUS}',interface='{DBUS}',member='NameOwnerChanged',arg0='{SERVICE}'"))?;
        let (owner,): (String,) = bus
            .with_proxy(DBUS, "/org/freedesktop/DBus", TIMEOUT)
            .method_call(DBUS, "GetNameOwner", (SERVICE,))?;
        bus.add_match_no_cb(&format!("type='signal',sender='{owner}',path='{PATH}',interface='{SERVICE}',member='ActiveChanged'"))?;
        Ok(Self(owner))
    }

    pub fn active(&self, bus: &Connection) -> dbus::Result<bool> {
        let (active,): (bool,) =
            bus.with_proxy(self.0.as_str(), PATH, TIMEOUT)
                .method_call(SERVICE, "GetActive", ())?;
        Ok(active)
    }

    pub fn change(&self, msg: &Message) -> Result<Option<bool>, &'static str> {
        if msg.msg_type() != MessageType::Signal {
            return Ok(None);
        }
        if msg.sender().as_deref() == Some(DBUS)
            && msg.member().as_deref() == Some("NameOwnerChanged")
            && msg.read1::<String>().as_deref() == Ok(SERVICE)
        {
            return Err("lock-unavailable");
        }
        if msg.sender().as_deref() == Some(&self.0)
            && msg.interface().as_deref() == Some(SERVICE)
            && msg.path().as_deref() == Some(PATH)
            && msg.member().as_deref() == Some("ActiveChanged")
        {
            return msg
                .read1::<bool>()
                .map(Some)
                .map_err(|_| "lock-unavailable");
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_unrelated_senders_and_rejects_malformed_lock_state() {
        let lock = ScreenLock(":1.42".into());
        let mut signal = Message::new_signal(PATH, SERVICE, "ActiveChanged").unwrap();
        signal.set_sender(Some(":1.7".into()));
        assert_eq!(lock.change(&signal), Ok(None));
        signal.set_sender(Some(":1.42".into()));
        assert!(lock.change(&signal).is_err());
        assert_eq!(lock.change(&signal.append1(true)), Ok(Some(true)));
    }
}
