"""İzole oturumda KWin'in ScreenSaver arayüzünü taklit eder."""
import os
import sys

import dbus.service
from dbus.mainloop.glib import DBusGMainLoop
from gi.repository import GLib

SERVICE = "org.freedesktop.ScreenSaver"


class ScreenSaver(dbus.service.Object):
    active = False

    @dbus.service.method(SERVICE, in_signature="", out_signature="b")
    def GetActive(self):
        return self.active

    @dbus.service.signal(SERVICE, signature="b")
    def ActiveChanged(self, active):
        pass

    @dbus.service.method("org.pawser.Test", in_signature="b", out_signature="")
    def SetLocked(self, active):
        self.active = active
        self.ActiveChanged(active)


if os.environ["HOME"] != os.environ["XDG_RUNTIME_DIR"] or "DBUS_SESSION_BUS_ADDRESS" not in os.environ:
    sys.exit(1)
DBusGMainLoop(set_as_default=True)
bus = dbus.SessionBus()
fixture = ScreenSaver(bus, "/ScreenSaver")
name = dbus.service.BusName(SERVICE, bus=bus, do_not_queue=True)
GLib.MainLoop().run()
