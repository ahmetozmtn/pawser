//! Subscribe before querying the initial state. Losing the verified service
//! terminates tracking rather than treating an unknown state as unlocked.
use dbus::{Message, MessageType, blocking::Connection};
use std::time::Duration;

const FREEDESKTOP_SERVICE: &str = "org.freedesktop.ScreenSaver";
const FREEDESKTOP_PATH: &str = "/ScreenSaver";
const GNOME_SERVICE: &str = "org.gnome.ScreenSaver";
const GNOME_PATH: &str = "/org/gnome/ScreenSaver";
const DBUS: &str = "org.freedesktop.DBus";
const TIMEOUT: Duration = Duration::from_secs(2);

pub struct ScreenLock {
    service: &'static str,
    path: &'static str,
    owner: String,
}

impl ScreenLock {
    pub fn watch(bus: &Connection) -> dbus::Result<Self> {
        let mut last_err = None;
        for (service, path) in [
            (FREEDESKTOP_SERVICE, FREEDESKTOP_PATH),
            (GNOME_SERVICE, GNOME_PATH),
        ] {
            match Self::watch_service(bus, service, path) {
                Ok(lock) => return Ok(lock),
                Err(err) => last_err = Some(err),
            }
        }
        Err(last_err.expect("at least one screen lock service"))
    }

    fn watch_service(
        bus: &Connection,
        service: &'static str,
        path: &'static str,
    ) -> dbus::Result<Self> {
        bus.add_match_no_cb(&format!(
            "type='signal',sender='{DBUS}',interface='{DBUS}',member='NameOwnerChanged',arg0='{service}'"
        ))?;
        let (owner,): (String,) = bus
            .with_proxy(DBUS, "/org/freedesktop/DBus", TIMEOUT)
            .method_call(DBUS, "GetNameOwner", (service,))?;
        bus.add_match_no_cb(&format!(
            "type='signal',sender='{owner}',path='{path}',interface='{service}',member='ActiveChanged'"
        ))?;
        Ok(Self {
            service,
            path,
            owner,
        })
    }

    pub fn active(&self, bus: &Connection) -> dbus::Result<bool> {
        let (active,): (bool,) = bus
            .with_proxy(self.owner.as_str(), self.path, TIMEOUT)
            .method_call(self.service, "GetActive", ())?;
        Ok(active)
    }

    pub fn change(&self, msg: &Message) -> Result<Option<bool>, &'static str> {
        if msg.msg_type() != MessageType::Signal {
            return Ok(None);
        }
        if msg.sender().as_deref() == Some(DBUS)
            && msg.member().as_deref() == Some("NameOwnerChanged")
            && msg.read1::<String>().as_deref() == Ok(self.service)
        {
            return Err("lock-unavailable");
        }
        if msg.sender().as_deref() == Some(self.owner.as_str())
            && msg.interface().as_deref() == Some(self.service)
            && msg.path().as_deref() == Some(self.path)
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
        let lock = ScreenLock {
            service: FREEDESKTOP_SERVICE,
            path: FREEDESKTOP_PATH,
            owner: ":1.42".into(),
        };
        let mut signal =
            Message::new_signal(FREEDESKTOP_PATH, FREEDESKTOP_SERVICE, "ActiveChanged").unwrap();
        signal.set_sender(Some(":1.7".into()));
        assert_eq!(lock.change(&signal), Ok(None));
        signal.set_sender(Some(":1.42".into()));
        assert!(lock.change(&signal).is_err());
        assert_eq!(lock.change(&signal.append1(true)), Ok(Some(true)));
    }

    #[test]
    fn tracks_gnome_screensaver_owner_and_owner_loss() {
        let lock = ScreenLock {
            service: GNOME_SERVICE,
            path: GNOME_PATH,
            owner: ":1.99".into(),
        };
        let mut signal = Message::new_signal(GNOME_PATH, GNOME_SERVICE, "ActiveChanged").unwrap();
        signal.set_sender(Some(":1.99".into()));
        assert_eq!(lock.change(&signal.append1(false)), Ok(Some(false)));

        let mut lost =
            Message::new_signal("/org/freedesktop/DBus", DBUS, "NameOwnerChanged").unwrap();
        lost.set_sender(Some(DBUS.into()));
        assert!(
            lock.change(&lost.append3(GNOME_SERVICE, ":1.99", ""))
                .is_err()
        );
    }
}
