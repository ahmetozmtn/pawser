use crate::{
    control::{self, Command},
    lock::ScreenLock,
};
use dbus::{
    MessageType,
    blocking::{Connection, stdintf::org_freedesktop_dbus::RequestNameReply},
    channel::Sender,
};
use pawser_core::LogicalPoint;
use std::{env, io::Write, os::unix::net::UnixStream, path::PathBuf, time::Duration};

const TIMEOUT: Duration = Duration::from_secs(2);
const SCRIPT: &str = "org.pawser.pointer";
const SCRIPTING: &str = "org.kde.kwin.Scripting";
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub struct Source {
    bus: Connection,
    owner: String,
    input_path: String,
    generation: u64,
}

pub enum Event {
    Position(LogicalPoint),
    Alive,
    Timeout,
    Control(Command, dbus::Message),
    Lock(bool),
    LockUnavailable,
}

// Plasma can pass a listening socket from kwin_wayland_wrapper to its child.
// Only accept that specific executable when it is the D-Bus owner's parent.
fn matches_compositor(peer: u32, owner: u32) -> bool {
    if peer == owner {
        return true;
    }
    let Ok(exe) = std::fs::read_link(format!("/proc/{peer}/exe")) else {
        return false;
    };
    if !exe.ends_with("kwin_wayland_wrapper") {
        return false;
    }
    std::fs::read_to_string(format!("/proc/{owner}/status")).is_ok_and(|status| {
        status
            .lines()
            .find_map(|line| line.strip_prefix("PPid:"))
            .and_then(|value| value.trim().parse::<u32>().ok())
            == Some(peer)
    })
}

impl Source {
    pub fn connect() -> Result<(Self, UnixStream)> {
        let bus = Connection::new_session()?;
        let dbus = bus.with_proxy("org.freedesktop.DBus", "/org/freedesktop/DBus", TIMEOUT);
        let (owner,): (String,) =
            dbus.method_call("org.freedesktop.DBus", "GetNameOwner", ("org.kde.KWin",))?;
        let (pid,): (u32,) = dbus.method_call(
            "org.freedesktop.DBus",
            "GetConnectionUnixProcessID",
            (&owner,),
        )?;
        let runtime = PathBuf::from(env::var_os("XDG_RUNTIME_DIR").ok_or("runtime")?);
        let socket = runtime.join(env::var_os("WAYLAND_DISPLAY").ok_or("display")?);
        if env::var_os("WAYLAND_SOCKET").is_some() || !runtime.is_absolute() {
            return Err("invalid display".into());
        }
        let stream = UnixStream::connect(socket)?;
        let peer = rustix::net::sockopt::socket_peercred(&stream)?;
        if !matches_compositor(peer.pid.as_raw_pid() as u32, pid) {
            return Err("session mismatch".into());
        }
        if bus.request_name(control::NAME, false, false, true)? != RequestNameReply::PrimaryOwner {
            return Err("already running".into());
        }
        let mut source = Self {
            bus,
            owner,
            input_path: String::new(),
            generation: 0,
        };
        source.disable()?;
        Ok((source, stream))
    }

    pub fn bus(&self) -> &Connection {
        &self.bus
    }

    pub fn disable(&mut self) -> Result<()> {
        let proxy = self
            .bus
            .with_proxy(self.owner.as_str(), "/Scripting", TIMEOUT);
        let (loaded,): (bool,) = proxy.method_call(SCRIPTING, "isScriptLoaded", (SCRIPT,))?;
        if loaded {
            let (ok,): (bool,) = proxy.method_call(SCRIPTING, "unloadScript", (SCRIPT,))?;
            if !ok {
                return Err("unload failed".into());
            }
        }
        self.input_path.clear();
        Ok(())
    }

    pub fn enable(&mut self) -> Result<()> {
        // A delayed call from a previous script may still be queued after unlock.
        self.generation += 1;
        self.input_path = format!("/Pawser/Input{}", self.generation);
        let mut file =
            tempfile::NamedTempFile::new_in(env::var_os("XDG_RUNTIME_DIR").ok_or("runtime")?)?;
        file.write_all(
            include_str!("pointer.js")
                .replace("@DESTINATION@", &self.bus.unique_name())
                .replace("@INPUT_PATH@", &self.input_path)
                .as_bytes(),
        )?;
        let path = file.path().to_str().ok_or("script path")?;
        let proxy = self
            .bus
            .with_proxy(self.owner.as_str(), "/Scripting", TIMEOUT);
        let (id,): (i32,) = proxy.method_call(SCRIPTING, "loadScript", (path, SCRIPT))?;
        if id < 0 {
            return Err("script rejected".into());
        }
        let script = self.bus.with_proxy(
            self.owner.as_str(),
            format!("/Scripting/Script{id}"),
            TIMEOUT,
        );
        let _: () = script.method_call("org.kde.kwin.Script", "run", ())?;
        Ok(())
    }

    pub fn reply(&self, msg: dbus::Message, status: &str) -> Result<()> {
        self.bus
            .send(msg.method_return().append1(status))
            .map_err(|_| "reply")?;
        self.bus.channel().flush();
        Ok(())
    }

    pub fn receive(&self, lock: &ScreenLock, wait: Duration) -> Result<Event> {
        let Some(msg) = self.bus.channel().blocking_pop_message(wait)? else {
            return Ok(Event::Timeout);
        };
        match lock.change(&msg) {
            Ok(Some(locked)) => return Ok(Event::Lock(locked)),
            Err(_) => return Ok(Event::LockUnavailable),
            Ok(None) => {}
        }
        if msg.msg_type() == MessageType::MethodCall
            && let Some(command) = Command::from_call(&msg)
        {
            return Ok(Event::Control(command, msg));
        }
        if msg.msg_type() != MessageType::MethodCall
            || msg.sender().as_deref() != Some(self.owner.as_str())
            || msg.path().as_deref() != Some(self.input_path.as_str())
            || msg.interface().as_deref() != Some("org.pawser.Input")
        {
            return Ok(Event::Timeout);
        }
        let event = match msg.member().as_deref() {
            Some("Position") => {
                let (x, y) = msg.read2::<i32, i32>()?;
                Event::Position(LogicalPoint::new(x.into(), y.into()))
            }
            Some("Alive") => Event::Alive,
            _ => return Ok(Event::Timeout),
        };
        self.bus
            .send(msg.method_return().append1(true))
            .map_err(|_| "reply")?;
        self.bus.channel().flush();
        Ok(event)
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        if !self.input_path.is_empty() {
            let _ = self.disable();
        }
    }
}
